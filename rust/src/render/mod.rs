//! 终端渲染引擎
//! 负责终端内容的渲染和处理颜色、样式等

use crate::core::TerminalState;

/// 颜色结构
#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    /// 创建新的颜色
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// 黑色
    pub fn black() -> Self {
        Self::new(0, 0, 0)
    }

    /// 白色
    pub fn white() -> Self {
        Self::new(255, 255, 255)
    }

    /// 红色
    pub fn red() -> Self {
        Self::new(255, 0, 0)
    }

    /// 绿色
    pub fn green() -> Self {
        Self::new(0, 255, 0)
    }

    /// 蓝色
    pub fn blue() -> Self {
        Self::new(0, 0, 255)
    }
}

/// 文本样式
#[derive(Debug, Clone, Copy)]
pub struct TextStyle {
    /// 前景色
    pub foreground: Color,
    /// 背景色
    pub background: Color,
    /// 是否粗体
    pub bold: bool,
    /// 是否斜体
    pub italic: bool,
    /// 是否下划线
    pub underline: bool,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            foreground: Color::white(),
            background: Color::black(),
            bold: false,
            italic: false,
            underline: false,
        }
    }
}

/// 渲染引擎
pub struct RenderEngine {
    /// 当前文本样式
    current_style: TextStyle,
}

impl RenderEngine {
    /// 创建新的渲染引擎
    pub fn new() -> Self {
        Self {
            current_style: TextStyle::default(),
        }
    }

    /// 渲染终端内容
    pub fn render(&self, terminal: &TerminalState) -> String {
        // 简单的文本渲染，返回终端内容
        terminal.get_content()
    }

    /// 设置文本样式
    pub fn set_style(&mut self, style: TextStyle) {
        self.current_style = style;
    }

    /// 重置文本样式
    pub fn reset_style(&mut self) {
        self.current_style = TextStyle::default();
    }

    /// 渲染带有样式的文本
    pub fn render_with_style(&self, text: &str) -> String {
        // 简单的样式渲染，实际应用中可能需要更复杂的实现
        text.to_string()
    }

    /// 计算渲染区域
    pub fn calculate_render_area(&self, terminal: &TerminalState) -> (u32, u32, u32, u32) {
        // 返回整个终端区域
        (0, 0, terminal.width, terminal.height)
    }
}
