package com.novaterm

import androidx.appcompat.app.AppCompatActivity
import android.os.Bundle
import android.widget.*
import android.content.SharedPreferences
import android.preference.PreferenceManager

class SettingsActivity : AppCompatActivity() {

    private lateinit var widthEditText: EditText
    private lateinit var heightEditText: EditText
    private lateinit var themeRadioGroup: RadioGroup
    private lateinit var fontSpinner: Spinner
    private lateinit var fontSizeEditText: EditText
    private lateinit var fontStyleRadioGroup: RadioGroup
    private lateinit var saveButton: Button
    private lateinit var resetButton: Button

    private lateinit var sharedPreferences: SharedPreferences

    // 字体选项
    private val fontOptions = arrayOf("Monospace", "Courier New", "Roboto Mono", "Source Code Pro", "Consolas")

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_settings)

        // 初始化 UI 组件
        widthEditText = findViewById(R.id.width_edit_text)
        heightEditText = findViewById(R.id.height_edit_text)
        themeRadioGroup = findViewById(R.id.theme_radio_group)
        fontSpinner = findViewById(R.id.font_spinner)
        fontSizeEditText = findViewById(R.id.font_size_edit_text)
        fontStyleRadioGroup = findViewById(R.id.font_style_radio_group)
        saveButton = findViewById(R.id.save_button)
        resetButton = findViewById(R.id.reset_button)

        // 初始化 SharedPreferences
        sharedPreferences = PreferenceManager.getDefaultSharedPreferences(this)

        // 设置字体选择器
        val fontAdapter = ArrayAdapter(this, android.R.layout.simple_spinner_item, fontOptions)
        fontAdapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item)
        fontSpinner.adapter = fontAdapter

        // 加载保存的设置
        loadSettings()

        // 设置保存按钮点击事件
        saveButton.setOnClickListener {
            saveSettings()
            finish()
        }

        // 设置重置按钮点击事件
        resetButton.setOnClickListener {
            resetSettings()
        }
    }

    // 加载保存的设置
    private fun loadSettings() {
        // 加载终端尺寸
        val width = sharedPreferences.getInt("terminal_width", 80)
        val height = sharedPreferences.getInt("terminal_height", 24)
        widthEditText.setText(width.toString())
        heightEditText.setText(height.toString())

        // 加载颜色主题
        val theme = sharedPreferences.getString("terminal_theme", "green")
        when (theme) {
            "default" -> findViewById<RadioButton>(R.id.theme_default).isChecked = true
            "dark" -> findViewById<RadioButton>(R.id.theme_dark).isChecked = true
            "light" -> findViewById<RadioButton>(R.id.theme_light).isChecked = true
            "green" -> findViewById<RadioButton>(R.id.theme_green).isChecked = true
            "blue" -> findViewById<RadioButton>(R.id.theme_blue).isChecked = true
        }

        // 加载字体设置
        val font = sharedPreferences.getString("terminal_font", "Monospace")
        val fontIndex = fontOptions.indexOf(font)
        if (fontIndex != -1) {
            fontSpinner.setSelection(fontIndex)
        }

        val fontSize = sharedPreferences.getInt("terminal_font_size", 16)
        fontSizeEditText.setText(fontSize.toString())

        val fontStyle = sharedPreferences.getString("terminal_font_style", "normal")
        if (fontStyle == "bold") {
            findViewById<RadioButton>(R.id.font_style_bold).isChecked = true
        } else {
            findViewById<RadioButton>(R.id.font_style_normal).isChecked = true
        }
    }

    // 保存设置
    private fun saveSettings() {
        val editor = sharedPreferences.edit()

        // 保存终端尺寸
        val width = widthEditText.text.toString().toIntOrNull() ?: 80
        val height = heightEditText.text.toString().toIntOrNull() ?: 24
        editor.putInt("terminal_width", width)
        editor.putInt("terminal_height", height)

        // 保存颜色主题
        val themeId = themeRadioGroup.checkedRadioButtonId
        val theme = when (themeId) {
            R.id.theme_default -> "default"
            R.id.theme_dark -> "dark"
            R.id.theme_light -> "light"
            R.id.theme_green -> "green"
            R.id.theme_blue -> "blue"
            else -> "green"
        }
        editor.putString("terminal_theme", theme)

        // 保存字体设置
        val font = fontSpinner.selectedItem.toString()
        editor.putString("terminal_font", font)

        val fontSize = fontSizeEditText.text.toString().toIntOrNull() ?: 16
        editor.putInt("terminal_font_size", fontSize)

        val fontStyleId = fontStyleRadioGroup.checkedRadioButtonId
        val fontStyle = if (fontStyleId == R.id.font_style_bold) "bold" else "normal"
        editor.putString("terminal_font_style", fontStyle)

        editor.apply()

        // 显示保存成功提示
        Toast.makeText(this, "Settings saved successfully", Toast.LENGTH_SHORT).show()
    }

    // 重置设置为默认值
    private fun resetSettings() {
        // 重置终端尺寸
        widthEditText.setText("80")
        heightEditText.setText("24")

        // 重置颜色主题
        findViewById<RadioButton>(R.id.theme_green).isChecked = true

        // 重置字体设置
        fontSpinner.setSelection(0) // Monospace
        fontSizeEditText.setText("16")
        findViewById<RadioButton>(R.id.font_style_normal).isChecked = true

        // 显示重置成功提示
        Toast.makeText(this, "Settings reset to default", Toast.LENGTH_SHORT).show()
    }
}
