//! Labs › Finish with Return and Labs › Send after pasting's strings: their
//! cards. Kept beside the main table so it stays under the source cap, like
//! `middle_mouse`.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Finish with Return", ["Zakończ klawiszem Return", "用 Return 结束", "Return で終了", "Mit Return beenden", "Terminar con Return", "Завершувати клавішею Return"]),
    ("Return finishes a tapped or locked dictation and pastes it, like the shortcut's second tap", ["Return kończy dyktowanie rozpoczęte stuknięciem lub zablokowane i je wkleja, jak drugie stuknięcie skrótu", "Return 会结束轻点开始或已锁定的听写并粘贴，就像再次轻点快捷键", "Return で、タップで開始またはロックした音声入力を終了して貼り付けます。ショートカットの 2 回目のタップと同じです", "Return beendet ein getipptes oder gesperrtes Diktat und fügt es ein, wie das zweite Tippen des Kürzels", "Return termina un dictado iniciado con un toque o bloqueado y lo pega, como el segundo toque del atajo", "Return завершує диктування, розпочате торканням або заблоковане, і вставляє його, як друге торкання комбінації"]),
    ("Send after pasting", ["Wyślij po wklejeniu", "粘贴后发送", "貼り付け後に送信", "Nach dem Einfügen senden", "Enviar tras pegar", "Надсилати після вставлення"]),
    ("Hex presses Return after pasting, so a chat box sends the message, if you're still in the app where you started", ["Hex naciska Return po wklejeniu, więc czat wysyła wiadomość, jeśli wciąż jesteś w aplikacji, w której zacząłeś", "粘贴后 Hex 会按下 Return，让聊天框发送消息，前提是你仍在开始时的应用中", "貼り付け後に Hex が Return を押し、チャット欄でメッセージが送信されます。開始したアプリにまだいる場合のみです", "Hex drückt nach dem Einfügen Return, sodass ein Chatfeld die Nachricht sendet, wenn du noch in der App bist, in der du begonnen hast", "Hex pulsa Return tras pegar, así que un chat envía el mensaje, si sigues en la app donde empezaste", "Hex натискає Return після вставлення, тож чат надсилає повідомлення, якщо ви досі в програмі, де почали"]),
];

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Finish with Return", "Terminer avec Entrée"),
    (
        "Return finishes a tapped or locked dictation and pastes it, like the shortcut's second tap",
        "Entrée termine une dictée lancée par appui ou verrouillée et la colle, comme le second appui du raccourci",
    ),
    ("Send after pasting", "Envoyer après le collage"),
    (
        "Hex presses Return after pasting, so a chat box sends the message, if you're still in the app where you started",
        "Hex appuie sur Entrée après le collage, pour qu'une discussion envoie le message, si vous êtes toujours dans l'app où vous avez commencé",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Finish with Return", "Concluir com Return"),
    (
        "Return finishes a tapped or locked dictation and pastes it, like the shortcut's second tap",
        "Return conclui um ditado iniciado com toque ou travado e o cola, como o segundo toque do atalho",
    ),
    ("Send after pasting", "Enviar após colar"),
    (
        "Hex presses Return after pasting, so a chat box sends the message, if you're still in the app where you started",
        "O Hex pressiona Return depois de colar, para que um chat envie a mensagem, se você ainda estiver no app onde começou",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Finish with Return", "Завершать клавишей Return"),
    (
        "Return finishes a tapped or locked dictation and pastes it, like the shortcut's second tap",
        "Return завершает диктовку, начатую нажатием или заблокированную, и вставляет её, как второе нажатие сочетания клавиш",
    ),
    ("Send after pasting", "Отправлять после вставки"),
    (
        "Hex presses Return after pasting, so a chat box sends the message, if you're still in the app where you started",
        "Hex нажимает Return после вставки, чтобы чат отправил сообщение, если вы всё ещё в приложении, где начали",
    ),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Finish with Return", "Befejezés a Return billentyűvel"),
    (
        "Return finishes a tapped or locked dictation and pastes it, like the shortcut's second tap",
        "A Return befejezi az érintéssel indított vagy zárolt diktálást, és beilleszti, mint a billentyűparancs második érintése",
    ),
    ("Send after pasting", "Küldés beillesztés után"),
    (
        "Hex presses Return after pasting, so a chat box sends the message, if you're still in the app where you started",
        "A Hex beillesztés után lenyomja a Return billentyűt, így a csevegőmező elküldi az üzenetet, ha még abban az alkalmazásban van, ahol elkezdte",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Finish with Return", "Return ile bitir"),
    (
        "Return finishes a tapped or locked dictation and pastes it, like the shortcut's second tap",
        "Return, dokunarak başlatılan veya kilitlenen dikteyi bitirir ve yapıştırır, kısayolun ikinci dokunuşu gibi",
    ),
    ("Send after pasting", "Yapıştırdıktan sonra gönder"),
    (
        "Hex presses Return after pasting, so a chat box sends the message, if you're still in the app where you started",
        "Hex yapıştırdıktan sonra Return'e basar, böylece sohbet kutusu iletiyi gönderir; başladığınız uygulamada hâlâ iseniz",
    ),
];
