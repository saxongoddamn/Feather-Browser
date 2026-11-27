Feather Browser 0.1 — экспериментальный исходный проект.
Для сборки на Windows: Rust stable (MSVC), Visual Studio Build Tools с C++ и Windows SDK, Microsoft WebView2 Evergreen Runtime.
https://rustup.rs/
https://visualstudio.microsoft.com/visual-cpp-build-tools/
https://developer.microsoft.com/microsoft-edge/webview2/
Запустите BUILD.cmd. При успешной сборке появится Feather.exe.
Ctrl+L: экран адреса и вкладок, Ctrl+T: новая вкладка, Ctrl+W: закрытие вкладки.
При переключении текущая страница уничтожается, сохраняется только URL; формы и позиция прокрутки могут потеряться. WebView2 может перехватывать клавиатурные сочетания; это необходимо проверить на Windows. Нет менеджера загрузок, истории, блокировщика рекламы и полноценной навигационной панели. Код не скомпилирован и не протестирован. Не используйте как основной браузер до проверки. Системный движок может потреблять значительный объем RAM, прирост не гарантируется.
