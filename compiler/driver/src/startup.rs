use crate::entry_point::EntryResult;

/// Builds the small target-specific adapter source around the private generated-function ABI.
#[must_use]
pub fn startup_source(result: EntryResult, function_symbol: &str) -> String {
    let (declaration, invocation, result_setup, success) = match result {
        EntryResult::I32 => (
            format!("extern int {function_symbol}(int *out_value);"),
            format!("{function_symbol}(&saenvar_result)"),
            "static int saenvar_result;".to_owned(),
            "ExitProcess((unsigned long)(unsigned int)saenvar_result);".to_owned(),
        ),
        EntryResult::Unit => (
            format!("extern int {function_symbol}(void);"),
            format!("{function_symbol}()"),
            String::new(),
            "ExitProcess(0ul);".to_owned(),
        ),
    };
    format!(
        r#"typedef unsigned long saenvar_u32;
__declspec(dllimport) __declspec(noreturn) void __stdcall ExitProcess(saenvar_u32);
__declspec(dllimport) void *__stdcall GetStdHandle(saenvar_u32);
__declspec(dllimport) int __stdcall WriteFile(void *, const void *, saenvar_u32, saenvar_u32 *, void *);
{result_setup}
static const char arithmetic_message[] = "SAENVAR: ArithmeticFailure\r\n";
static const char status_message[] = "SAENVAR: invalid internal status\r\n";
static saenvar_u32 saenvar_bytes_written;
static void report(const char *message, saenvar_u32 length) {{
    saenvar_bytes_written = 0;
    void *handle = GetStdHandle((saenvar_u32)-12);
    if (handle != (void *)0 && handle != (void *)-1) {{
        (void)WriteFile(handle, message, length, &saenvar_bytes_written, (void *)0);
    }}
}}
{declaration}
__declspec(noreturn) void saenvar_startup(void) {{
    int status = {invocation};
    if (status == 0) {{ {success} }}
    if (status == 1) {{
        report(arithmetic_message, (saenvar_u32)(sizeof(arithmetic_message) - 1));
        ExitProcess(0xE0000001ul);
    }}
    report(status_message, (saenvar_u32)(sizeof(status_message) - 1));
    ExitProcess(0xE0000002ul);
}}
"#
    )
}

#[cfg(test)]
mod tests {
    use super::startup_source;
    use crate::entry_point::EntryResult;

    #[test]
    fn startup_reads_i32_result_only_after_success() {
        let source = startup_source(EntryResult::I32, "__saenvar_fn_0000000000000000");
        assert!(source.contains("if (status == 0) { ExitProcess"));
        assert!(source.contains("__saenvar_fn_0000000000000000(&saenvar_result)"));
        assert!(!source.contains("/GS-"));
        assert!(source.contains("0xE0000001ul"));
        assert!(source.contains("SAENVAR: invalid internal status"));
        assert!(source.contains("0xE0000002ul"));
    }
}
