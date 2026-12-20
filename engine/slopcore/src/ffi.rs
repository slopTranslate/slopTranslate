//! C ABI. Every entry point returns a heap string the caller frees with `slop_free`.
//! Never panics across the boundary: panics become `{"error": "..."}`.

use std::ffi::{c_char, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn to_c(s: String) -> *mut c_char {
    // serde_json escapes NUL, so this only fails on a bug; fall back to a fixed error.
    CString::new(s)
        .unwrap_or_else(|_| CString::new(r#"{"error":"interior NUL in output"}"#).unwrap())
        .into_raw()
}

fn call(input: *const c_char, f: fn(&str) -> String) -> *mut c_char {
    let r = catch_unwind(AssertUnwindSafe(|| {
        if input.is_null() {
            return r#"{"error":"null input"}"#.to_string();
        }
        // SAFETY: caller passes a NUL-terminated string that stays valid for the call.
        let s = unsafe { CStr::from_ptr(input) };
        match s.to_str() {
            Ok(s) => f(s),
            Err(_) => r#"{"error":"input is not valid UTF-8"}"#.to_string(),
        }
    }));
    to_c(r.unwrap_or_else(|p| {
        let msg = p
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| p.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown".into());
        serde_json::json!({ "error": format!("internal panic: {msg}") }).to_string()
    }))
}

/// Build the LLM request. Input/output JSON documented in include/slopcore.h.
#[no_mangle]
pub extern "C" fn slop_build_request(input_json: *const c_char) -> *mut c_char {
    call(input_json, crate::build_request_json)
}

/// Precise pack terms present in the output but not in what the user said (max 4).
#[no_mangle]
pub extern "C" fn slop_terms_added(input_json: *const c_char) -> *mut c_char {
    call(input_json, crate::terms_added_json)
}

/// Pre-paste guard: {"said","output","kind","mode","precision"?,"context"?} -> {"ok","issues":[...]}.
#[no_mangle]
pub extern "C" fn slop_check(input_json: *const c_char) -> *mut c_char {
    call(input_json, crate::check_json)
}

/// Tidy the model's text before the paste: {"text","target"?,"plus"?} -> {"text"}.
#[no_mangle]
pub extern "C" fn slop_tidy(input_json: *const c_char) -> *mut c_char {
    call(input_json, crate::tidy_json)
}

/// Slop score of what was said: {"said"} -> {"score","fillers","removed_words","spans"}.
#[no_mangle]
pub extern "C" fn slop_score(input_json: *const c_char) -> *mut c_char {
    call(input_json, crate::score_json)
}

/// Learn from a fix: {"pasted","now"} -> {"fixes":[{"heard","meant"}]} (word swaps that sound alike, else []).
#[no_mangle]
pub extern "C" fn slop_learn(input_json: *const c_char) -> *mut c_char {
    call(input_json, crate::learn_json)
}

/// Free a string returned by this library. NULL is a no-op.
#[no_mangle]
pub extern "C" fn slop_free(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: ptr came from CString::into_raw in this library and is freed once.
        drop(unsafe { CString::from_raw(ptr) });
    }));
}
