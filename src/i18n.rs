/// UI language detection and helpers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Zh,
}

impl Lang {
    /// Detect language from the Windows display language.
    pub fn detect() -> Self {
        let lang_id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
        let primary = lang_id & 0x03FF;
        if primary == 0x04 {
            Lang::Zh
        } else {
            Lang::En
        }
    }

    /// Pick the string for the current language.
    pub fn t(self, en: &'static str, zh: &'static str) -> &'static str {
        match self {
            Lang::En => en,
            Lang::Zh => zh,
        }
    }
}

pub const CALIBRATION_PHRASES_EN: &[&str] = &[
    "Hello, testing one two three. This is my normal speaking voice.",
    "The quick brown fox jumps over the lazy dog near the river bank.",
    "I'm recording a video and want my audio to sound clear and loud.",
];

pub const CALIBRATION_PHRASES_ZH: &[&str] = &[
    "你好，测试一二三。这是我正常说话的音量。",
    "春天来了，河边的柳树发出了嫩芽。",
    "我正在录制视频，希望声音清晰又响亮。",
];
