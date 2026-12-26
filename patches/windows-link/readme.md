# windows-link (Windows 7 patch)

Local patch over `windows-link` `0.2.1` to redirect `CoTaskMemFree`,
`CoTaskMemAlloc`, and `CoCreateFreeThreadedMarshaler` from `combase.dll`
(Windows 8+) to `ole32.dll` (Windows 7+).

`ole32.dll` exports both functions on Windows 7 through Windows 11 (on Windows
8+, `ole32.dll` forwards them to `combase.dll`).
