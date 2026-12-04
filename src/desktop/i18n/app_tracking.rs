//! Labs › App tracking's strings: its card. Kept beside the main table so it
//! stays under the source cap, like `finish_return`.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("App tracking", ["Śledzenie aplikacji", "应用跟踪", "アプリの追跡", "App-Verfolgung", "Seguimiento de apps", "Відстеження застосунку"]),
    ("Escape and Return act on a dictation only in the app where you started it", ["Escape i Return działają na dyktowanie tylko w aplikacji, w której je rozpoczęto", "Escape 和 Return 只在你开始听写的应用中对听写生效", "Escape と Return は、音声入力を始めたアプリでのみ音声入力に作用します", "Escape und Return wirken nur in der App auf ein Diktat, in der du es gestartet hast", "Escape y Return actúan sobre un dictado solo en la app donde lo iniciaste", "Escape і Return діють на диктування лише в застосунку, де ви його розпочали"]),
];

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("App tracking", "Suivi de l'app"),
    (
        "Escape and Return act on a dictation only in the app where you started it",
        "Échap et Entrée n'agissent sur une dictée que dans l'app où vous l'avez lancée",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("App tracking", "Rastreamento de app"),
    (
        "Escape and Return act on a dictation only in the app where you started it",
        "Escape e Return agem sobre um ditado apenas no app em que você o iniciou",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("App tracking", "Отслеживание приложения"),
    (
        "Escape and Return act on a dictation only in the app where you started it",
        "Escape и Return действуют на диктовку только в приложении, где вы её начали",
    ),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("App tracking", "Alkalmazáskövetés"),
    (
        "Escape and Return act on a dictation only in the app where you started it",
        "Az Escape és a Return csak abban az alkalmazásban hat a diktálásra, ahol elindította",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("App tracking", "Uygulama takibi"),
    (
        "Escape and Return act on a dictation only in the app where you started it",
        "Escape ve Return, dikteye yalnızca onu başlattığınız uygulamada etki eder",
    ),
];
