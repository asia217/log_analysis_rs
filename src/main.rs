#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use eframe::egui;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;

mod log_parser; // 声明 log_parser 模块
mod log_table_ui; // 声明 log_table_ui 模块

use log_parser::{LogAnalyzer, LogInformation};
use log_table_ui::LogTableUi;

// 1. 定义我们的主程序结构体
#[derive(Default)]
struct LogAnalyzerApp {
    // 用于存储所有日志数据
    log_analyzer: Arc<Mutex<LogAnalyzer>>, // 使用 Arc<Mutex> 在多线程间共享数据

    // 标记文件是否正在解析中
    is_parsing: Arc<Mutex<bool>>,

    // 当前加载的文件路径
    loaded_file_path: Option<PathBuf>,

    // UI 组件的状态
    log_table_ui: LogTableUi,
}

impl LogAnalyzerApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_custom_fonts(&cc.egui_ctx);
        Self {
            log_analyzer: Arc::new(Mutex::new(LogAnalyzer::default())),
            is_parsing: Arc::new(Mutex::new(false)),
            loaded_file_path: None,
            log_table_ui: LogTableUi::default(),
        }
    }

    // 异步解析文件，避免阻塞 UI 线程
    fn parse_file_async(&mut self, ctx: &egui::Context, path: PathBuf) {
        if *self.is_parsing.lock().unwrap() {
            return;
        }
        *self.is_parsing.lock().unwrap() = true;

        let log_analyzer_arc = self.log_analyzer.clone();
        let is_parsing_arc = self.is_parsing.clone();
        let ctx_clone = ctx.clone();

        // ⭐️ 核心修复：克隆一份路径给后台解析线程使用
        let path_for_thread = path.clone();

        // 在新线程中执行文件解析
        thread::spawn(move || {
            let mut analyzer = log_analyzer_arc.lock().unwrap();
            // ⭐️ 这里使用克隆的路径
            match analyzer.parse_file(&path_for_thread) {
                Ok(_) => println!("文件解析成功: {:?}", path_for_thread),
                Err(e) => eprintln!("文件解析失败: {}", e),
            }
            *is_parsing_arc.lock().unwrap() = false;
            ctx_clone.request_repaint(); // 解析完成后请求 UI 刷新
        });

        // ⭐️ 原来的路径留给 UI 线程更新界面
        self.loaded_file_path = Some(path);
    }
}

impl eframe::App for LogAnalyzerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();  // ← 从 ui 里拿 ctx

        egui::TopBottomPanel::top("top_panel").show(&ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.heading("日志分析工具 (重写版)");
                ui.add_space(20.0);

                if *self.is_parsing.lock().unwrap() {
                    ui.colored_label(egui::Color32::YELLOW, "正在解析文件...");
                } else {
                    ui.colored_label(egui::Color32::RED, "拖拽 log 文件到该页面的任意位置");
                }

                if let Some(path) = &self.loaded_file_path {
                    ui.label(format!("当前文件: {}", path.display()));
                }
            });
            ui.add_space(8.0);
        });

        egui::CentralPanel::default().show(&ctx, |ui| {
            let analyzer = self.log_analyzer.lock().unwrap();
            let all_logs = &analyzer.all_logs;
            self.log_table_ui.ui(ui, all_logs);
        });

        if !ctx.input(|i| i.raw.dropped_files.is_empty()) {
            let dropped_files = ctx.input(|i| i.raw.dropped_files.clone());
            if let Some(file) = dropped_files.first() {
                if let Some(path) = &file.path {
                    self.parse_file_async(&ctx, path.clone());
                }
            }
        }
    }
}
// 配置中文字体 (保持不变)
fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    // fonts.font_data.insert(
    //     "my_chinese_font".to_owned(),
    //     egui::FontData::from_static(include_bytes!("msyh.ttc")),
    // );

    fonts.font_data.insert(
        "my_chinese_font".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!("msyh.ttc"))),
        //  ↑ 加上 Arc::new()
    );
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "my_chinese_font".to_owned());
    fonts
        .families
        .get_mut(&egui::FontFamily::Monospace)
        .unwrap()
        .push("my_chinese_font".to_owned());
    ctx.set_fonts(fonts);
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0]) // 窗口稍微大一点
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    // eframe::run_native(
    //     "Log Analysis Tool",
    //     options,
    //     Box::new(|cc| Box::new(LogAnalyzerApp::new(cc))),
    // )

    eframe::run_native(
        "Log Analysis Tool",
        options,
        Box::new(|cc| Ok(Box::new(LogAnalyzerApp::new(cc)))),
        //            ↑ 加上 Ok()
    )
}
