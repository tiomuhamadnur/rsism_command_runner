#![doc = include_str!("../readme.md")]
#![no_std]

/// Defines an external function to import.
///
/// Patched for Windows 7 compatibility: `CoTaskMemFree`, `CoTaskMemAlloc`, and
/// `CoCreateFreeThreadedMarshaler` are imported from `ole32.dll` instead of
/// `combase.dll` (which does not exist on Windows 7). On Windows 8+,
/// `ole32.dll` forwards them to `combase.dll`.
#[cfg(all(windows, target_arch = "x86"))]
#[macro_export]
macro_rules! link {
    ("combase.dll" $abi:literal fn CoTaskMemFree $($function:tt)*) => (
        #[link(name = "ole32.dll", kind = "raw-dylib", modifiers = "+verbatim", import_name_type = "undecorated")]
        extern $abi {
            pub fn CoTaskMemFree $($function)*;
        }
    );
    ("combase.dll" $abi:literal fn CoTaskMemAlloc $($function:tt)*) => (
        #[link(name = "ole32.dll", kind = "raw-dylib", modifiers = "+verbatim", import_name_type = "undecorated")]
        extern $abi {
            pub fn CoTaskMemAlloc $($function)*;
        }
    );
    ("combase.dll" $abi:literal fn CoCreateFreeThreadedMarshaler $($function:tt)*) => (
        #[link(name = "ole32.dll", kind = "raw-dylib", modifiers = "+verbatim", import_name_type = "undecorated")]
        extern $abi {
            pub fn CoCreateFreeThreadedMarshaler $($function)*;
        }
    );
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim", import_name_type = "undecorated")]
        extern $abi {
            $(#[link_name=$link_name])?
            pub fn $($function)*;
        }
    )
}

/// Defines an external function to import.
///
/// Patched for Windows 7 compatibility: `CoTaskMemFree`, `CoTaskMemAlloc`, and
/// `CoCreateFreeThreadedMarshaler` are imported from `ole32.dll` instead of
/// `combase.dll` (which does not exist on Windows 7). On Windows 8+,
/// `ole32.dll` forwards them to `combase.dll`.
#[cfg(all(windows, not(target_arch = "x86")))]
#[macro_export]
macro_rules! link {
    ("combase.dll" $abi:literal fn CoTaskMemFree $($function:tt)*) => (
        #[link(name = "ole32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
        extern $abi {
            pub fn CoTaskMemFree $($function)*;
        }
    );
    ("combase.dll" $abi:literal fn CoTaskMemAlloc $($function:tt)*) => (
        #[link(name = "ole32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
        extern $abi {
            pub fn CoTaskMemAlloc $($function)*;
        }
    );
    ("combase.dll" $abi:literal fn CoCreateFreeThreadedMarshaler $($function:tt)*) => (
        #[link(name = "ole32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
        extern $abi {
            pub fn CoCreateFreeThreadedMarshaler $($function)*;
        }
    );
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim")]
        extern $abi {
            $(#[link_name=$link_name])?
            pub fn $($function)*;
        }
    )
}

/// Defines an external function to import.
#[cfg(not(windows))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        extern $abi {
            pub fn $($function)*;
        }
    )
}
