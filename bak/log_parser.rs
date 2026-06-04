use chrono::NaiveDateTime;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
    Exception,
}

impl Default for LogLevel {
    fn default() -> Self {
        LogLevel::Info
    }
}

#[derive(Default, Debug, Clone)]
pub struct LogInformation {
    pub date_time: NaiveDateTime,
    pub level: LogLevel,
    pub elapsed_time_ms: Option<i64>,
    pub log_id: Option<String>,
    pub content: String,
}

#[derive(Default)]
pub struct LogAnalyzer {
    pub all_logs: Vec<LogInformation>,
}

impl LogAnalyzer {
    pub fn parse_file(&mut self, file_path: &Path) -> Result<(), String> {
        self.all_logs.clear();

        let file = File::open(file_path).map_err(|e| format!("无法打开文件: {}", e))?;
        let reader = io::BufReader::new(file);

        let mut send_log_map: HashMap<String, NaiveDateTime> = HashMap::new();

        // 修复刚才的 Warning: 用官方推荐的新方法获取默认时间 (1970-01-01)
        let default_time = NaiveDateTime::from_timestamp_opt(0, 0).unwrap();

        for (line_num, line_result) in reader.lines().enumerate() {
            let line = match line_result {
                Ok(l) => l,
                Err(e) => {
                    self.all_logs.push(LogInformation {
                        date_time: default_time,
                        level: LogLevel::Exception,
                        content: format!("读取行 {} 失败: {}", line_num + 1, e),
                        ..Default::default()
                    });
                    continue;
                }
            };

            if line.trim().is_empty() {
                self.all_logs.push(LogInformation {
                    content: "".to_string(),
                    ..Default::default()
                });
                continue;
            }

            match self.parse_log_line(&line, &mut send_log_map) {
                Ok(log_info) => self.all_logs.push(log_info),
                Err(_) => {
                    self.all_logs.push(LogInformation {
                        date_time: default_time,
                        level: LogLevel::Exception,
                        content: format!("日志格式解析异常: {}", line),
                        ..Default::default()
                    });
                }
            }
        }
        Ok(())
    }

    fn parse_log_line(
        &self,
        line: &str,
        send_log_map: &mut HashMap<String, NaiveDateTime>,
    ) -> Result<LogInformation, String> {
        // 🚀 终极优化：直接通过固定长度切分时间和内容，规避一切类型和生命周期错误
        // "2026-06-01 16:18:07.2275 " 刚好占前 24 个字符
        if line.len() < 24 || !line.is_char_boundary(24) {
            return Err("数据行过短或非标准时间戳格式".to_string());
        }

        let date_time_str = &line[0..24]; // 取前 24 个字符作为时间
        let rest_of_line = line[24..].trim_start(); // 剩下的部分去掉开头空格

        let date_time = NaiveDateTime::parse_from_str(date_time_str, "%Y-%m-%d %H:%M:%S%.f")
            .map_err(|e| format!("时间解析失败: {}", e))?;

        let mut log_info = LogInformation {
            date_time,
            content: rest_of_line.to_string(),
            ..Default::default()
        };

        // 判断级别
        if rest_of_line.contains("ERROR")
            || rest_of_line.contains("False")
            || rest_of_line.contains("超时")
            || rest_of_line.contains("索引超出")
            || rest_of_line.contains("未将对象")
            || rest_of_line.contains("错误")
        {
            if !(rest_of_line.contains("m_middlenotok") || rest_of_line.contains("dn_lackttr")) {
                log_info.level = LogLevel::Error;
            }
        } else if rest_of_line.contains("WARN") {
            log_info.level = LogLevel::Warn;
        }

        // 提取 Opid 并进行 O(1) 耗时计算
        if let Some(opid_start_idx) = rest_of_line.find("opid->") {
            let opid = rest_of_line[opid_start_idx + "opid->".len()..]
                .trim()
                .to_string();
            log_info.log_id = Some(opid.clone());

            if rest_of_line.contains("send") {
                send_log_map.insert(opid, date_time);
            } else if rest_of_line.contains("rev") {
                if let Some(send_time) = send_log_map.get(&opid) {
                    let duration = date_time.signed_duration_since(*send_time);
                    log_info.elapsed_time_ms = Some(duration.num_milliseconds());
                } else {
                    log_info.level = LogLevel::Exception;
                }
            }
        }

        if rest_of_line.contains("rev")
            && !rest_of_line.contains("委托")
            && log_info.log_id.is_some()
        {
            if log_info.elapsed_time_ms == Some(0) {
                log_info.level = LogLevel::Exception;
            }
        }

        Ok(log_info)
    }
}
