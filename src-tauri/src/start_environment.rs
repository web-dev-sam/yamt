/// Sets the environment variable `name` to `value` for this process and the ones it starts. Called only from
/// `run()`'s start, before Tauri, GTK or logging: no other thread may exist yet (plan §2 #43, #210).
#[expect(
    unsafe_code,
    reason = "std::env::set_var needs it since edition 2024; the one allowed site (plan §2 #43)"
)]
pub(crate) fn set_before_any_thread(name: &str, value: &str) {
    // SAFETY: `main()` calls `run()` first and `run()` calls this before it starts Tauri, GTK or logging: no other thread exists yet.
    unsafe { std::env::set_var(name, value) };
}
