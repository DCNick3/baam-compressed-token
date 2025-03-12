use std::panic::UnwindSafe;

use anyhow::Context as _;

use crate::context::CodecContext;

unsafe fn downcast_error(error: anyhow::Error) -> *mut std::os::raw::c_char {
    unsafe { downcast_string(format!("{:?}", error)) }
}

unsafe fn downcast_string(s: String) -> *mut std::os::raw::c_char {
    std::ffi::CString::new(s).unwrap().into_raw()
}

unsafe fn wrap_fn<T, P>(
    error: &mut *mut std::os::raw::c_char,
    output: &mut P,
    f: impl FnOnce() -> anyhow::Result<T> + UnwindSafe,
    map_output: impl FnOnce(T) -> P,
    output_none: impl FnOnce() -> P,
) {
    let res = std::panic::catch_unwind(f)
        .map_err(|err| {
            let err = err
                .downcast_ref::<&str>()
                .map(|err| err.to_string())
                .or_else(|| err.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "<unknown error>".to_string());

            anyhow::anyhow!("Panic occurred: {}", err)
        })
        .and_then(|v| v);

    unsafe {
        match res {
            Ok(out) => {
                *error = std::ptr::null_mut();
                *output = map_output(out)
            }
            Err(err) => {
                *error = downcast_error(err);
                *output = output_none();
            }
        }
    }
}

unsafe fn wrap_str_fn(
    error: &mut *mut std::os::raw::c_char,
    output: &mut *mut std::os::raw::c_char,
    f: impl FnOnce() -> anyhow::Result<String> + UnwindSafe,
) {
    unsafe { wrap_fn(error, output, f, |s| downcast_string(s), std::ptr::null_mut) }
}

#[repr(C)]
pub struct EnvironmentInfo {
    pub key_id: *const std::os::raw::c_char,
    pub issuer: *const std::os::raw::c_char,
    pub audience: *const std::os::raw::c_char,
}

#[repr(C)]
pub struct EnvironmentInfos {
    pub begin: *const EnvironmentInfo,
    pub count: u32,
}

pub struct OpaqueContext;

/// Allocate a new compression context
///
/// # Safety
///
/// - `environments` points to a valid [EnvironmentInfos] struct
/// - `environments->begin` is valid for `environments->count` objects
/// - each of the EnvironmentInfos has `key_id`, `issuer` and `audience` to be valid UTF-8 C string pointers
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bct_create_context(
    environments: &EnvironmentInfos,
    error: &mut *mut std::os::raw::c_char,
    output: &mut *mut OpaqueContext,
) {
    let environments =
        unsafe { std::slice::from_raw_parts(environments.begin, environments.count as usize) };

    let f = || {
        let environments = environments
            .iter()
            .map(|info| -> anyhow::Result<_> {
                let key_id = unsafe { std::ffi::CStr::from_ptr(info.key_id) }
                    .to_str()
                    .context("key_id invalid")?
                    .to_string();
                let issuer = unsafe { std::ffi::CStr::from_ptr(info.issuer) }
                    .to_str()
                    .context("issuer invalid")?
                    .to_string();
                let audience = unsafe { std::ffi::CStr::from_ptr(info.audience) }
                    .to_str()
                    .context("audience invalid")?
                    .to_string();

                Ok(crate::context::EnvironmentInfo {
                    key_id,
                    issuer,
                    audience,
                })
            })
            .collect::<anyhow::Result<Vec<_>>>()?;

        Ok(Box::new(CodecContext::with_static_data(
            crate::context::EnvironmentInfos {
                infos: environments,
            },
        )))
    };

    unsafe {
        wrap_fn(
            error,
            output,
            f,
            |s| Box::into_raw(s) as *mut OpaqueContext,
            std::ptr::null_mut,
        )
    }
}

/// Free context allocated by [bct_create_context]
///
/// # Safety
///
/// - `context` points to context allocated with [bct_create_context] and not yet deallocated
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bct_free_context(context: *mut OpaqueContext) {
    unsafe {
        drop(Box::from_raw(context));
    }
}

/// Compress a JWT token
///
/// Will write either to the `error` or `output` reference. Make sure to free that string with [bct_free_string].
///
/// # Safety
///
/// - `context` points to context allocated with [bct_create_context] and not yet deallocated
/// - `jwt` points to a valid C string
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bct_compress_jwt(
    context: *const OpaqueContext,
    jwt: *const std::os::raw::c_char,
    error: &mut *mut std::os::raw::c_char,
    output: &mut *mut std::os::raw::c_char,
) {
    let context = unsafe { &*(context as *const CodecContext) };
    let jwt = unsafe { std::ffi::CStr::from_ptr(jwt) };

    unsafe {
        wrap_str_fn(error, output, || {
            let jwt = jwt.to_str().context("Decoding JWT as UTF-8")?;

            crate::compress_jwt(context, jwt).context("Compressing JWT")
        })
    }
}

/// Decompress a JWT token compressed by [bct_compress_jwt]
///
/// Will write either to the `error` or `output` reference. Make sure to free that string with [bct_free_string].
///
/// # Safety
///
/// - `context` points to context allocated with [bct_create_context] and not yet deallocated
/// - `compressed` points to a valid C string
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bct_decompress_jwt(
    context: *const OpaqueContext,
    compressed: *const std::os::raw::c_char,
    error: &mut *mut std::os::raw::c_char,
    output: &mut *mut std::os::raw::c_char,
) {
    let context = unsafe { &*(context as *const CodecContext) };
    let compressed = unsafe { std::ffi::CStr::from_ptr(compressed) };

    unsafe {
        wrap_str_fn(error, output, || {
            let compressed = compressed.to_str().context("Decoding JWT as UTF-8")?;

            crate::decompress_jwt(context, compressed).context("Decompressing JWT")
        })
    }
}

/// Free a string returned by [bct_compress_jwt] or [bct_decompress_jwt]
///
/// # Safety
///
/// - `compressed` points to a valid C string that was returned from either [bct_compress_jwt] or [bct_decompress_jwt]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bct_free_string(string: *mut std::os::raw::c_char) {
    unsafe { drop(std::ffi::CString::from_raw(string)) }
}
