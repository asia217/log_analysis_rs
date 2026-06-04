use crate::log_parser::{LogInformation, LogLevel};
use eframe::egui;
use egui_extras::{Column, TableBuilder};

pub struct LogTableUi {
    pub filter_text: String,
}

impl Default for LogTableUi {
    fn default() -> Self {
        Self {
            filter_text: String::new(),
        }
    }
}

impl LogTableUi {
    pub fn ui(&mut self, ui: &mut egui::Ui, all_logs: &[LogInformation]) {
        // 过滤条件 UI
        ui.horizontal(|ui| {
            ui.label("过滤内容:");
            ui.text_edit_singleline(&mut self.filter_text);
        });
        ui.add_space(8.0);

        let filtered_logs: Vec<&LogInformation> = if self.filter_text.is_empty() {
            all_logs.iter().collect()
        } else {
            let filter_lower = self.filter_text.to_lowercase();
            all_logs
                .iter()
                .filter(|log| log.content.to_lowercase().contains(&filter_lower))
                .collect()
        };

        // 【核心修复】：在 TableBuilder 可变借用 ui 之前，提前获取系统默认文本颜色
        let default_text_color = ui.visuals().text_color();

        // 高性能日志表格
        TableBuilder::new(ui)
            .striped(true)
            .vscroll(true)
            .auto_shrink([false, false])
            .min_scrolled_height(0.0)
            // 🚀 修复1：按比例分配列宽，将 min_width 替换为你当前版本支持的 at_least
            .column(Column::initial(180.0).resizable(true)) // 时间列
            .column(Column::initial(80.0).resizable(true)) // 耗时列
            .column(Column::initial(150.0).resizable(true)) // ID列
            .column(Column::remainder().at_least(200.0)) // 内容列：占满剩余所有空间，最小200
            .header(25.0, |mut header| {
                header.col(|ui| {
                    ui.strong("日志时间");
                });
                header.col(|ui| {
                    ui.strong("耗时(ms)");
                });
                header.col(|ui| {
                    ui.strong("日志Id");
                });
                header.col(|ui| {
                    ui.strong("日志内容");
                });
            })
            .body(|body| {
                // 将关键字定义在闭包外部（或者闭包顶部），方便后续修改
                let red_keywords = ["未将对象", "ERROR", "异常", "失败", "错误","超时","索引超出"];
                let blue_keywords = ["重试", "忽略", "取消", "跳过", "缺纸","缺少碳带",
                "打印头未贴合","下部单元未就位","安全罩壳被打开","小翻板处于未关闭状态","封烫温度超温"];

                body.rows(20.0, filtered_logs.len(), |mut row| {
                    let row_index = row.index(); 
                    let log = filtered_logs[row_index];

                    // 🚀 新的颜色判定逻辑：优先匹配红色，再匹配蓝色，最后默认
                    let text_color = if red_keywords.iter().any(|&k| log.content.contains(k)) {
                        egui::Color32::RED
                    } else if blue_keywords.iter().any(|&k| log.content.contains(k)) {
                        // egui::Color32::BLUE 在深色模式下太暗了容易看不清，这里用 from_rgb 调了一个亮一点的蓝色
                        egui::Color32::from_rgb(80, 150, 255) 
                    } else {
                        // 强烈建议使用 default_text_color，而不是写死 BLACK。
                        // 因为 default_text_color 会根据系统的亮/暗模式自动变成黑色或白色。
                        default_text_color 
                    };

                    row.col(|ui| {
                        let time_str = log.date_time.format("%Y-%m-%d %H:%M:%S%.3f").to_string();
                        ui.add(egui::Label::new(egui::RichText::new(time_str).color(text_color)).truncate(true));
                    });
                    row.col(|ui| {
                        if let Some(elapsed) = log.elapsed_time_ms {
                            ui.add(egui::Label::new(egui::RichText::new(elapsed.to_string()).color(text_color)).truncate(true));
                        }
                    });
                    row.col(|ui| {
                        if let Some(id) = &log.log_id {
                            ui.add(egui::Label::new(egui::RichText::new(id).color(text_color)).truncate(true));
                        }
                    });
                    row.col(|ui| {
                        ui.add(egui::Label::new(egui::RichText::new(&log.content).color(text_color)).truncate(true));
                    });
                });
            });
    }
}
