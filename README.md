# rt-translate

A desk tool for talking with customers. It reads what you copy, and it can turn a reply you write in your own language into the customer's language.

It does not install software, and it does not write into the system profile. Everything it saves stays in the folder that contains the program.

## Prerequisites

- Windows or Linux. The Windows file is a zip of `rt-translate.exe`. The Linux file is an AppImage.
- On Windows, Microsoft Edge WebView2 is already installed. This app does not download or install it.
- On Linux, the computer allows an AppImage to run. That usually means FUSE is available. The AppImage is not installed as a package.
- The app is allowed to read and write the clipboard.
- A writable folder next to the program. Keys go in `keys.env`. The webview profile goes in `app-data`. Move those two with the program.
- A TypeSafe key for Jev, from [console.typesafe.ai](https://console.typesafe.ai), and a DeepSeek key. Paste a key once in the app. Leave a field blank to keep the saved one.

## Shortcut

Copy a reply in your language, then press `Ctrl+Alt+C` while rt-translate is open. The customer-language text replaces the clipboard. Paste it. The shortcut is not installed into the system. It works only while the app is running.
