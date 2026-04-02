package com.novaterm

import androidx.appcompat.app.AppCompatActivity
import android.os.Bundle
import android.widget.Button
import android.widget.EditText
import android.widget.TextView
import android.widget.LinearLayout
import android.view.KeyEvent
import java.util.Stack
import org.json.JSONArray
import android.content.SharedPreferences
import android.preference.PreferenceManager

class MainActivity : AppCompatActivity() {

    private lateinit var outputTextView: TextView
    private lateinit var commandEditText: EditText
    private lateinit var executeButton: Button
    private lateinit var clearButton: Button
    private lateinit var settingsButton: Button
    private lateinit var newTabButton: Button
    private lateinit var tabContainer: LinearLayout

    // 标签页相关
    private val tabs = mutableListOf<TerminalTab>()
    private var currentTabIndex = 0
    private val MAX_TABS = 8 // 标签页数量限制

    // 命令历史记录 - 每个标签页独立
    private val commandHistories = mutableListOf<Stack<String>>()
    private val historyIndices = mutableListOf<Int>()

    // 共享偏好设置
    private lateinit var sharedPreferences: SharedPreferences

    // 终端标签页数据类
    data class TerminalTab(
        val id: Int,
        var name: String,
        val tabView: LinearLayout
    )

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        outputTextView = findViewById(R.id.output_text_view)
        commandEditText = findViewById(R.id.command_edit_text)
        executeButton = findViewById(R.id.execute_button)
        clearButton = findViewById(R.id.clear_button)
        settingsButton = findViewById(R.id.settings_button)
        newTabButton = findViewById(R.id.new_tab_button)
        tabContainer = findViewById<LinearLayout>(R.id.tab_container)

        // 初始化 SharedPreferences
        sharedPreferences = PreferenceManager.getDefaultSharedPreferences(this)

        // 创建第一个默认标签页
        createNewTab()

        // 加载并应用保存的设置
        loadAndApplySettings()

        // 设置执行按钮点击事件
        executeButton.setOnClickListener {
            executeCommand()
        }

        // 设置清除按钮点击事件
        clearButton.setOnClickListener {
            outputTextView.text = ""
        }

        // 设置设置按钮点击事件
        settingsButton.setOnClickListener {
            val intent = android.content.Intent(this, SettingsActivity::class.java)
            startActivity(intent)
        }

        // 设置新标签页按钮点击事件
        newTabButton.setOnClickListener {
            createNewTab()
        }

        // 设置命令输入框的键盘事件
        commandEditText.setOnKeyListener { _, keyCode, event ->
            if (event.action == KeyEvent.ACTION_DOWN) {
                when (keyCode) {
                    KeyEvent.KEYCODE_ENTER -> {
                        executeCommand()
                        true
                    }
                    KeyEvent.KEYCODE_DPAD_UP -> {
                        navigateHistory(true)
                        true
                    }
                    KeyEvent.KEYCODE_DPAD_DOWN -> {
                        navigateHistory(false)
                        true
                    }
                    KeyEvent.KEYCODE_TAB -> {
                        handleTabComplete()
                        true
                    }
                    else -> false
                }
            } else {
                false
            }
        }
    }

    // 加载并应用保存的设置
    private fun loadAndApplySettings() {
        // 加载终端尺寸
        val width = sharedPreferences.getInt("terminal_width", 80)
        val height = sharedPreferences.getInt("terminal_height", 24)
        setTerminalSizeNative(width, height)

        // 加载颜色主题
        val theme = sharedPreferences.getString("terminal_theme", "green")
        applyTheme(theme)

        // 加载字体设置
        val font = sharedPreferences.getString("terminal_font", "Monospace")
        val fontSize = sharedPreferences.getInt("terminal_font_size", 16)
        val fontStyle = sharedPreferences.getString("terminal_font_style", "normal")
        applyFontSettings(font, fontSize, fontStyle)
    }

    // 应用颜色主题
    private fun applyTheme(theme: String?) {
        when (theme) {
            "default" -> {
                outputTextView.setBackgroundColor(resources.getColor(R.color.terminal_background_default))
                outputTextView.setTextColor(resources.getColor(R.color.terminal_text_default))
            }
            "dark" -> {
                outputTextView.setBackgroundColor(resources.getColor(R.color.terminal_background_dark))
                outputTextView.setTextColor(resources.getColor(R.color.terminal_text_dark))
            }
            "light" -> {
                outputTextView.setBackgroundColor(resources.getColor(R.color.terminal_background_light))
                outputTextView.setTextColor(resources.getColor(R.color.terminal_text_light))
            }
            "green" -> {
                outputTextView.setBackgroundColor(resources.getColor(R.color.terminal_background_green))
                outputTextView.setTextColor(resources.getColor(R.color.terminal_text_green))
            }
            "blue" -> {
                outputTextView.setBackgroundColor(resources.getColor(R.color.terminal_background_blue))
                outputTextView.setTextColor(resources.getColor(R.color.terminal_text_blue))
            }
        }
    }

    // 应用字体设置
    private fun applyFontSettings(font: String?, fontSize: Int, fontStyle: String?) {
        // 设置字体
        outputTextView.typeface = android.graphics.Typeface.create(font, if (fontStyle == "bold") android.graphics.Typeface.BOLD else android.graphics.Typeface.NORMAL)
        // 设置字体大小
        outputTextView.textSize = fontSize.toFloat()
    }

    // 创建新标签页
    private fun createNewTab() {
        if (tabs.size >= MAX_TABS) {
            android.widget.Toast.makeText(this, "Maximum number of tabs reached", android.widget.Toast.LENGTH_SHORT).show()
            return
        }

        val tabId = tabs.size + 1
        val tabName = "Terminal $tabId"

        // 创建标签页视图
        val tabView = android.widget.LinearLayout(this)
        tabView.layoutParams = android.widget.LinearLayout.LayoutParams(
            android.widget.LinearLayout.LayoutParams.WRAP_CONTENT,
            android.widget.LinearLayout.LayoutParams.MATCH_PARENT
        )
        tabView.orientation = android.widget.LinearLayout.HORIZONTAL
        tabView.setBackgroundColor(resources.getColor(android.R.color.transparent))
        tabView.setPadding(16, 8, 16, 8)
        tabView.setOnClickListener {
            switchTab(tabs.size)
        }

        // 创建标签页名称文本视图
        val tabNameView = android.widget.TextView(this)
        tabNameView.layoutParams = android.widget.LinearLayout.LayoutParams(
            android.widget.LinearLayout.LayoutParams.WRAP_CONTENT,
            android.widget.LinearLayout.LayoutParams.MATCH_PARENT
        )
        tabNameView.text = tabName
        tabNameView.setTextColor(resources.getColor(android.R.color.white))
        tabNameView.gravity = android.view.Gravity.CENTER_VERTICAL
        tabNameView.setPadding(0, 0, 8, 0)

        // 创建关闭按钮
        val closeButton = android.widget.Button(this)
        closeButton.layoutParams = android.widget.LinearLayout.LayoutParams(
            android.widget.LinearLayout.LayoutParams.WRAP_CONTENT,
            android.widget.LinearLayout.LayoutParams.MATCH_PARENT
        )
        closeButton.text = "×"
        closeButton.setTextColor(resources.getColor(android.R.color.white))
        closeButton.setBackgroundColor(resources.getColor(android.R.color.transparent))
        closeButton.setTextSize(16f)
        closeButton.setOnClickListener {
            closeTab(tabs.size)
        }

        // 将视图添加到标签页视图中
        tabView.addView(tabNameView)
        tabView.addView(closeButton)

        // 将标签页视图添加到标签页容器中
        tabContainer.addView(tabView)

        // 创建新的终端标签页
        val newTab = TerminalTab(tabId, tabName, tabView)
        tabs.add(newTab)

        // 加载命令历史记录
        val history = loadCommandHistory(tabId)
        commandHistories.add(history)
        historyIndices.add(history.size)

        // 切换到新标签页
        switchTab(tabs.size - 1)

        // 初始化终端
        val initMessage = initTerminalNative()
        outputTextView.text = initMessage

        // 设置终端大小
        val width = sharedPreferences.getInt("terminal_width", 80)
        val height = sharedPreferences.getInt("terminal_height", 24)
        setTerminalSizeNative(width, height)
    }

    // 切换标签页
    private fun switchTab(index: Int) {
        if (index < 0 || index >= tabs.size) return

        // 更新当前标签页索引
        currentTabIndex = index

        // 更新标签页样式
        updateTabStyles()

        // 这里可以添加加载标签页内容的逻辑
        // 目前简化处理，只更新终端初始化
        val initMessage = initTerminalNative()
        outputTextView.text = initMessage
    }

    // 关闭标签页
    private fun closeTab(index: Int) {
        if (index < 0 || index >= tabs.size) return

        // 不能关闭最后一个标签页
        if (tabs.size == 1) {
            android.widget.Toast.makeText(this, "Cannot close the last tab", android.widget.Toast.LENGTH_SHORT).show()
            return
        }

        // 移除标签页视图
        tabContainer.removeView(tabs[index].tabView)

        // 移除标签页数据
        tabs.removeAt(index)
        commandHistories.removeAt(index)
        historyIndices.removeAt(index)

        // 如果关闭的是当前标签页，切换到前一个标签页
        if (currentTabIndex >= index) {
            currentTabIndex = maxOf(0, currentTabIndex - 1)
        }

        // 更新标签页样式
        updateTabStyles()

        // 切换到当前标签页
        switchTab(currentTabIndex)
    }

    // 更新标签页样式
    private fun updateTabStyles() {
        for (i in tabs.indices) {
            val tab = tabs[i]
            if (i == currentTabIndex) {
                // 当前标签页样式
                tab.tabView.setBackgroundColor(resources.getColor(android.R.color.darker_gray))
            } else {
                // 非当前标签页样式
                tab.tabView.setBackgroundColor(resources.getColor(android.R.color.transparent))
            }
        }
    }

    // 执行命令
    private fun executeCommand() {
        val command = commandEditText.text.toString()
        if (command.isNotEmpty()) {
            // 添加到当前标签页的命令历史
            val currentHistory = commandHistories[currentTabIndex]
            currentHistory.push(command)
            historyIndices[currentTabIndex] = currentHistory.size

            // 执行命令
            val result = executeCommandNative(command)
            val terminalContent = getTerminalContentNative()
            outputTextView.text = "$result\n\nTerminal Content:\n$terminalContent"

            // 清空命令输入框
            commandEditText.text.clear()
        }
    }

    // 导航命令历史
    private fun navigateHistory(up: Boolean) {
        val currentHistory = commandHistories[currentTabIndex]
        if (currentHistory.isEmpty()) return

        val currentHistoryIndex = historyIndices[currentTabIndex]

        if (up) {
            // 向上导航（上一个命令）
            if (currentHistoryIndex > 0) {
                val newIndex = currentHistoryIndex - 1
                historyIndices[currentTabIndex] = newIndex
                commandEditText.setText(currentHistory[newIndex])
                commandEditText.setSelection(commandEditText.text.length)
            }
        } else {
            // 向下导航（下一个命令）
            if (currentHistoryIndex < currentHistory.size - 1) {
                val newIndex = currentHistoryIndex + 1
                historyIndices[currentTabIndex] = newIndex
                commandEditText.setText(currentHistory[newIndex])
                commandEditText.setSelection(commandEditText.text.length)
            } else if (currentHistoryIndex == currentHistory.size - 1) {
                // 到达历史记录末尾，清空输入框
                historyIndices[currentTabIndex] = currentHistory.size
                commandEditText.text.clear()
            }
        }
    }

    // 处理命令自动补全
    private fun handleTabComplete() {
        val currentText = commandEditText.text.toString()
        if (currentText.isNotEmpty()) {
            // 调用 JNI 方法获取补全建议
            val completionsJson = autocompleteCommandNative(currentText)
            try {
                val completionsArray = JSONArray(completionsJson)
                if (completionsArray.length() > 0) {
                    if (completionsArray.length() == 1) {
                        // 只有一个补全项，直接应用
                        val completion = completionsArray.getString(0)
                        commandEditText.setText(completion)
                        commandEditText.setSelection(completion.length)
                    } else {
                        // 多个补全项，显示所有建议
                        val completions = mutableListOf<String>()
                        for (i in 0 until completionsArray.length()) {
                            completions.add(completionsArray.getString(i))
                        }
                        outputTextView.text = "\nCompletions:\n" + completions.joinToString("\n")
                    }
                }
            } catch (e: Exception) {
                outputTextView.text = "Error parsing completions: ${e.message}"
            }
        }
    }

    // 加载命令历史记录
    private fun loadCommandHistory(tabId: Int): Stack<String> {
        val history = Stack<String>()
        val historyKey = "command_history_$tabId"
        val historyString = sharedPreferences.getString(historyKey, "")
        if (!historyString.isNullOrEmpty()) {
            val historyArray = historyString.split("\n")
            for (command in historyArray) {
                if (!command.isBlank()) {
                    history.push(command)
                }
            }
        }
        return history
    }

    // 保存命令历史记录
    private fun saveCommandHistory(tabId: Int, history: Stack<String>) {
        val historyKey = "command_history_$tabId"
        val historyString = history.joinToString("\n")
        sharedPreferences.edit().putString(historyKey, historyString).apply()
    }

    // 保存所有标签页的命令历史
    private fun saveAllCommandHistories() {
        for (i in tabs.indices) {
            val tab = tabs[i]
            val history = commandHistories[i]
            saveCommandHistory(tab.id, history)
        }
    }

    // 应用退出时保存命令历史
    override fun onDestroy() {
        super.onDestroy()
        saveAllCommandHistories()
    }

    // JNI 方法声明
    private external fun initTerminalNative(): String
    private external fun executeCommandNative(command: String): String
    private external fun getTerminalContentNative(): String
    private external fun setTerminalSizeNative(width: Int, height: Int): String
    private external fun autocompleteCommandNative(prefix: String): String

    companion object {
        // 加载 Rust 库
        init {
            System.loadLibrary("novaterm_core")
        }
    }
}