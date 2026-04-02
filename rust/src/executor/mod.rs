//! 命令执行器
//! 负责执行命令和处理命令结果

use std::process::{Command, Stdio};

/// 命令执行结果
#[derive(Debug)]
pub struct CommandResult {
    /// 命令输出
    pub output: String,
    /// 命令错误输出
    pub error: String,
    /// 退出码
    pub exit_code: i32,
}

/// 命令执行器
pub struct CommandExecutor {
    /// 工作目录
    pub working_dir: String,
}

impl CommandExecutor {
    /// 创建新的命令执行器
    pub fn new(working_dir: &str) -> Self {
        Self {
            working_dir: working_dir.to_string(),
        }
    }

    /// 执行命令
    pub fn execute(&self, command: &str) -> CommandResult {
        // 简单的命令执行实现
        // 实际应用中可能需要更复杂的处理，如处理管道、重定向等
        
        // 解析命令和参数
        let parts: Vec<&str> = command.trim().split_whitespace().collect();
        if parts.is_empty() {
            return CommandResult {
                output: "".to_string(),
                error: "".to_string(),
                exit_code: 0,
            };
        }

        let cmd = parts[0];
        let args = &parts[1..];

        // 执行命令
        let output = Command::new(cmd)
            .args(args)
            .current_dir(&self.working_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                let exit_code = output.status.code().unwrap_or(-1);

                CommandResult {
                    output: stdout,
                    error: stderr,
                    exit_code,
                }
            }
            Err(e) => {
                CommandResult {
                    output: "".to_string(),
                    error: format!("Error executing command: {}", e),
                    exit_code: -1,
                }
            }
        }
    }

    /// 执行命令并获取输出
    pub fn execute_with_output(&self, command: &str) -> String {
        let result = self.execute(command);
        format!("{}{}", result.output, result.error)
    }

    /// 设置工作目录
    pub fn set_working_dir(&mut self, working_dir: &str) {
        self.working_dir = working_dir.to_string();
    }

    /// 获取工作目录
    pub fn get_working_dir(&self) -> &str {
        &self.working_dir
    }
}
