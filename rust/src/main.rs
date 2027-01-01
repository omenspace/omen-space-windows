use omen_space_diagnostics::{get_capabilities, is_unsafe_ec_board};
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let board_id = match args.as_slice() {
        [] => detect_board_id(),
        [flag, board_id] if flag == "--board-id" && !board_id.trim().is_empty() => {
            Ok(board_id.clone())
        }
        [flag] if flag == "--help" || flag == "-h" => {
            println!("Usage: omen-space-diagnostics [--board-id ID]");
            return ExitCode::SUCCESS;
        }
        _ => Err("Usage: omen-space-diagnostics [--board-id ID]".to_owned()),
    };

    match board_id {
        Ok(id) => {
            let board = get_capabilities(&id);
            println!("Board ID: {}", board.board_id);
            println!("Exact match: {}", board.exact_match);
            println!("Built-in profile: {:#?}", board.profile);
            println!("Board ID in EC blocklist: {}", is_unsafe_ec_board(&id, None));
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
fn detect_board_id() -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let windows = env::var_os("SystemRoot").ok_or("SystemRoot is unavailable")?;
    let powershell =
        std::path::PathBuf::from(windows).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let output = Command::new(powershell)
        .creation_flags(CREATE_NO_WINDOW)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "$ErrorActionPreference = 'Stop'; [Console]::OutputEncoding = [Text.Encoding]::UTF8; $board = Get-CimInstance -ClassName Win32_BaseBoard | Select-Object -First 1; if ($board.Product) { [Console]::WriteLine($board.Product) }",
        ])
        .output()
        .map_err(|err| format!("Could not query Windows baseboard information: {err}"))?;
    if !output.status.success() {
        return Err(format!(
            "Windows baseboard query failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let product = String::from_utf8(output.stdout).map_err(|err| err.to_string())?;
    let product = product.trim();
    if product.is_empty() {
        return Err("Windows returned no baseboard product ID".to_owned());
    }
    Ok(product.to_owned())
}

#[cfg(not(windows))]
fn detect_board_id() -> Result<String, String> {
    Err("Automatic detection requires Windows. Pass --board-id ID for an offline lookup.".to_owned())
}
