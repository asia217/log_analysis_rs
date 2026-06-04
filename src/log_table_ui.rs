use crate::log_parser::{LogInformation, LogLevel};
use eframe::egui;
use egui_extras::{Column, TableBuilder};

pub struct LogTableUi {
    pub patient_name: String,
    pub filter_text: String,
    pub show_red_only: bool,
    pub show_green_only: bool,

    last_patient_name: String,
    last_filter_text: String,
    last_show_red: bool,
    last_show_green: bool,
    last_log_count: usize,

    filtered_indices: Vec<usize>,
}

impl Default for LogTableUi {
    fn default() -> Self {
        Self {
            patient_name: String::new(),
            filter_text: String::new(),
            show_red_only: false,
            show_green_only: false,
            last_patient_name: String::new(),
            last_filter_text: String::new(),
            last_show_red: false,
            last_show_green: false,
            last_log_count: 0,
            filtered_indices: Vec::new(),
        }
    }
}

impl LogTableUi {
    pub fn ui(&mut self, ui: &mut egui::Ui, all_logs: &[LogInformation]) {
        let default_text_color = ui.visuals().text_color();

        let red_keywords = ["未将对象", "ERROR", "异常", "失败", "错误", "超时", "索引超出"];
        let green_keywords = [
            "重试", "忽略", "取消", "跳过", "缺纸", "缺少碳带",
            "打印头未贴合", "下部单元未就位", "安全罩壳被打开", "小翻板处于未关闭状态", "封烫温度超温"
        ];

        egui::Frame::group(ui.style())
            .inner_margin(12.0)
            .rounding(5.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("👤 患者名称:");
                    
                    let patient_res = ui.add(
                        egui::TextEdit::singleline(&mut self.patient_name)
                            .id_source("patient_input")
                            .desired_width(120.0)
                            .hint_text("如:张三")
                    );
                    
                    if patient_res.changed() {
                        self.filter_text.clear();
                        self.show_red_only = false;
                        self.show_green_only = false;
                    }
                    
                    ui.add_space(15.0);
                    ui.separator(); 
                    ui.add_space(15.0);
                    
                    ui.label("🔍 过滤内容:");
                    
                    ui.add(
                        egui::TextEdit::singleline(&mut self.filter_text)
                            .id_source("filter_input")
                            .desired_width(150.0)
                            .hint_text("模糊查询...")
                    );
                    
                    ui.add_space(15.0);
                    ui.separator();
                    ui.add_space(15.0);

                    ui.checkbox(&mut self.show_red_only, "🔴 仅看红字");
                    ui.add_space(5.0);
                    ui.checkbox(&mut self.show_green_only, "🟢 仅看绿字");

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let clear_btn = egui::Button::new("🧹 清理所有条件").fill(egui::Color32::from_rgb(180, 50, 50));
                        if ui.add(clear_btn).clicked() {
                            self.patient_name.clear();
                            self.filter_text.clear();
                            self.show_red_only = false;
                            self.show_green_only = false;
                        }
                    });
                });
            });
            
        ui.add_space(8.0);

        let needs_update = self.patient_name != self.last_patient_name ||
                           self.filter_text != self.last_filter_text ||
                           self.show_red_only != self.last_show_red ||
                           self.show_green_only != self.last_show_green ||
                           all_logs.len() != self.last_log_count;

        if needs_update {
            self.filtered_indices.clear(); 

            let mut start_idx = 0;
            let mut end_idx = all_logs.len();

            // =========================================================
            // 🚀 神级性能优化：绝不在遍历中使用 .to_lowercase() 分配内存！
            // =========================================================
            
            if !self.patient_name.is_empty() {
                let p_name = &self.patient_name; // 中文直接原文匹配
                let mut first = None;
                let mut last = None;
                
                for (i, log) in all_logs.iter().enumerate() {
                    // 🚀 零内存分配：直接对比字节，速度快如闪电
                    if log.content.contains(p_name) {
                        if first.is_none() { first = Some(i); }
                        last = Some(i);
                    }
                }
                start_idx = first.unwrap_or(0);
                end_idx = last.map(|x| x + 1).unwrap_or(0);
            }

            let has_text_filter = !self.filter_text.is_empty();
            let filter_raw = &self.filter_text;
            // 🚀 提前准备好大写和小写的搜索词，而不是去转换日志
            let filter_upper = self.filter_text.to_uppercase();
            let filter_lower = self.filter_text.to_lowercase();
            
            let color_active = self.show_red_only || self.show_green_only;

            for i in start_idx..end_idx {
                let log = &all_logs[i];
                let mut keep = true;

                if has_text_filter {
                    // 🚀 零内存分配：只要包含原词、全大写、或者全小写，就算匹配成功
                    if !log.content.contains(filter_raw) && 
                       !log.content.contains(&filter_upper) && 
                       !log.content.contains(&filter_lower) {
                        keep = false;
                    }
                }

                if keep && color_active {
                    let is_red = red_keywords.iter().any(|&k| log.content.contains(k));
                    let is_green = green_keywords.iter().any(|&k| log.content.contains(k));
                    
                    let keep_red = self.show_red_only && is_red;
                    let keep_green = self.show_green_only && is_green;

                    if !keep_red && !keep_green {
                        keep = false;
                    }
                }

                if keep {
                    self.filtered_indices.push(i);
                }
            }

            self.last_patient_name = self.patient_name.clone();
            self.last_filter_text = self.filter_text.clone();
            self.last_show_red = self.show_red_only;
            self.last_show_green = self.show_green_only;
            self.last_log_count = all_logs.len();
        }
     
        TableBuilder::new(ui)
            .striped(true)
            .vscroll(true)
            .auto_shrink([false, false])
            .min_scrolled_height(0.0)
            .column(Column::initial(180.0).resizable(true)) 
            .column(Column::initial(80.0).resizable(true))  
            .column(Column::initial(150.0).resizable(true)) 
            .column(Column::remainder().at_least(200.0))    
            .header(25.0, |mut header| {
                header.col(|ui| { ui.strong("日志时间"); });
                header.col(|ui| { ui.strong("耗时(ms)"); });
                header.col(|ui| { ui.strong("日志Id"); });
                header.col(|ui| { ui.strong("日志内容"); });
            })
            .body(|body| {
                body.rows(20.0, self.filtered_indices.len(), |mut row| {
                    let row_index = row.index(); 
                    let actual_log_index = self.filtered_indices[row_index]; 
                    let log = &all_logs[actual_log_index];

                    let is_red = red_keywords.iter().any(|&k| log.content.contains(k));
                    let is_green = green_keywords.iter().any(|&k| log.content.contains(k));

                    let text_color = if is_red {
                        egui::Color32::RED
                    } else if is_green {
                        egui::Color32::from_rgb(30, 160, 30) 
                    } else {
                        default_text_color 
                    };
                    row.col(|ui| {
                        let time_str = log.date_time.format("%Y-%m-%d %H:%M:%S%.3f").to_string();
                        ui.add(egui::Label::new(egui::RichText::new(time_str).color(text_color)).truncate());
                    });
                    row.col(|ui| {
                        if let Some(elapsed) = log.elapsed_time_ms {
                            ui.add(egui::Label::new(egui::RichText::new(elapsed.to_string()).color(text_color)).truncate());
                        }
                    });
                    row.col(|ui| {
                        if let Some(id) = &log.log_id {
                            ui.add(egui::Label::new(egui::RichText::new(id).color(text_color)).truncate());
                        }
                    });
                    row.col(|ui| {
                        ui.add(egui::Label::new(egui::RichText::new(&log.content).color(text_color)).truncate());
                    });
                });
            });
    }
}