//! JNI 接口实现
//! 负责与 Kotlin 代码进行交互

use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::jstring;
use std::ffi::CString;

use crate::core::TerminalCore;

/// 全局终端核心实例
static mut TERMINAL_CORE: Option<TerminalCore> = None;

/// 初始化终端
#[no_mangle]
pub extern "C" fn Java_com_novaterm_MainActivity_initTerminalNative(
    env: *mut JNIEnv,
    _class: JClass
) -> jstring {
    // 初始化终端核心
    unsafe {
        TERMINAL_CORE = Some(TerminalCore::new(80, 24));
    }

    let message = "Novaterm Terminal initialized";
    let c_string = CString::new(message).unwrap();
    unsafe {
        env.as_mut().unwrap().new_string(c_string.to_str().unwrap()).unwrap().into_raw()
    }
}

/// 执行命令
#[no_mangle]
pub extern "C" fn Java_com_novaterm_MainActivity_executeCommandNative(
    env: *mut JNIEnv,
    _class: JClass,
    command: JString
) -> jstring {
    // 获取命令字符串
        let command: String = unsafe {
            let command_ptr = env.as_mut().unwrap().get_string(&command).unwrap();
            command_ptr.into()
        };

    // 执行命令
    let output = unsafe {
        match &raw mut TERMINAL_CORE {
            core_ptr => match &mut *core_ptr {
                Some(core) => core.execute_command(&command),
                None => "Terminal not initialized".to_string(),
            }
        }
    };

    // 返回命令输出
    let c_string = CString::new(output).unwrap();
    unsafe {
        env.as_mut().unwrap().new_string(c_string.to_str().unwrap()).unwrap().into_raw()
    }
}

/// 获取终端内容
#[no_mangle]
pub extern "C" fn Java_com_novaterm_MainActivity_getTerminalContentNative(
    env: *mut JNIEnv,
    _class: JClass
) -> jstring {
    // 获取终端内容
    let content = unsafe {
        match &raw const TERMINAL_CORE {
            core_ptr => match &*core_ptr {
                Some(core) => core.state.get_content(),
                None => "Terminal not initialized".to_string(),
            }
        }
    };

    // 返回终端内容
    let c_string = CString::new(content).unwrap();
    unsafe {
        env.as_mut().unwrap().new_string(c_string.to_str().unwrap()).unwrap().into_raw()
    }
}

/// 设置终端大小
#[no_mangle]
pub extern "C" fn Java_com_novaterm_MainActivity_setTerminalSizeNative(
    env: *mut JNIEnv,
    _class: JClass,
    width: i32,
    height: i32
) -> jstring {
    // 设置终端大小
    unsafe {
        let core_ptr = &raw mut TERMINAL_CORE;
        match &mut *core_ptr {
            Some(core) => {
                core.state.set_size(width as u32, height as u32);
                let message = format!("Terminal size set to {}x{}", width, height);
                let c_string = CString::new(message).unwrap();
                env.as_mut().unwrap().new_string(c_string.to_str().unwrap()).unwrap().into_raw()
            },
            None => {
                let message = "Terminal not initialized";
                let c_string = CString::new(message).unwrap();
                env.as_mut().unwrap().new_string(c_string.to_str().unwrap()).unwrap().into_raw()
            }
        }
    }
}

/// 命令自动补全
#[no_mangle]
pub extern "C" fn Java_com_novaterm_MainActivity_autocompleteCommandNative(
    env: *mut JNIEnv,
    _class: JClass,
    prefix: JString
) -> jstring {
    // 获取前缀字符串
        let prefix: String = unsafe {
            let prefix_ptr = env.as_mut().unwrap().get_string(&prefix).unwrap();
            prefix_ptr.into()
        };

    // 执行命令自动补全
    let completions = unsafe {
        match &raw const TERMINAL_CORE {
            core_ptr => match &*core_ptr {
                Some(core) => core.autocomplete_command(&prefix),
                None => Vec::new(),
            }
        }
    };

    // 将补全结果转换为 JSON 字符串
    let completions_json = serde_json::to_string(&completions).unwrap();
    let c_string = CString::new(completions_json).unwrap();
    unsafe {
        env.as_mut().unwrap().new_string(c_string.to_str().unwrap()).unwrap().into_raw()
    }
}
