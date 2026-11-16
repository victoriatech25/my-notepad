//! `파일 → 새 창` (PLAN.md §7 단일 인스턴스 결정의 예외, P6-K).
//!
//! 자기 실행 파일을 `--new-window --cascade`로 한 번 더 띄운다. 창마다 프로세스가 따로라서
//! 한 창이 멈추거나 죽어도 다른 창에 영향이 없다.
//!
//! - Windows·기타: 실행 파일을 바로 실행한다.
//! - macOS: `.app` 안에서 실행 중이면 `open -n -a <앱> --args …` (OS가 `.app`을 하나만 띄우므로 `-n`이 필요),
//!   개발 빌드처럼 `.app` 밖이면 실행 파일을 바로 실행한다.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// 새 창 프로세스에 넘기는 인자: 단일 인스턴스를 건너뛰고, 창을 조금 비켜 띄운다.
const ARGS: [&str; 2] = ["--new-window", "--cascade"];

/// 새 창을 띄울 때 실행할 프로그램과 인자.
fn launch_plan(exe: &Path, is_macos: bool) -> (PathBuf, Vec<OsString>) {
    let own_args = ARGS.iter().map(OsString::from);
    if is_macos && let Some(bundle) = app_bundle(exe) {
        let mut args: Vec<OsString> =
            vec!["-n".into(), "-a".into(), bundle.into(), "--args".into()];
        args.extend(own_args);
        return (PathBuf::from("/usr/bin/open"), args);
    }
    (exe.to_path_buf(), own_args.collect())
}

/// `…/Name.app/Contents/MacOS/실행파일`이면 `…/Name.app`.
fn app_bundle(exe: &Path) -> Option<PathBuf> {
    let macos_dir = exe.parent()?;
    let contents = macos_dir.parent()?;
    let bundle = contents.parent()?;
    let is_bundle = macos_dir.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app";
    is_bundle.then(|| bundle.to_path_buf())
}

/// 새 창(새 프로세스)을 띄운다. 띄운 프로세스가 끝나기를 기다리지 않는다.
pub fn spawn() -> io::Result<()> {
    let exe = std::env::current_exe()?;
    let (program, args) = launch_plan(&exe, cfg!(target_os = "macos"));
    let mut command = Command::new(program);
    command
        .args(args)
        // 부모의 표준 입출력을 물려주지 않는다 (부모 출력을 기다리는 쪽이 새 창 때문에 끝나지 않게).
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // 디버그 빌드(콘솔 프로그램)에서도 콘솔 창이 따로 뜨지 않게 한다.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn()?;
    // 끝난 자식이 좀비로 남지 않게 거둔다 (macOS의 `open`은 바로 끝난다).
    std::thread::Builder::new()
        .name("new-window-wait".into())
        .spawn(move || {
            let _ = child.wait();
        })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_executable_is_run_directly() {
        for is_macos in [false, true] {
            let exe = Path::new("/opt/tools/my-notepad");
            let (program, args) = launch_plan(exe, is_macos);
            assert_eq!(program, exe);
            assert_eq!(args, ["--new-window", "--cascade"]);
        }
    }

    #[test]
    fn macos_bundle_goes_through_open_n() {
        let exe = Path::new("/Applications/Vic Notepad.app/Contents/MacOS/my-notepad");
        let (program, args) = launch_plan(exe, true);
        assert_eq!(program, Path::new("/usr/bin/open"));
        assert_eq!(
            args,
            [
                "-n",
                "-a",
                "/Applications/Vic Notepad.app",
                "--args",
                "--new-window",
                "--cascade"
            ]
        );
        // 같은 경로라도 macOS가 아니면 실행 파일을 바로 실행한다.
        assert_eq!(launch_plan(exe, false).0, exe);
    }

    #[test]
    fn bundle_detection_needs_exact_layout() {
        assert_eq!(app_bundle(Path::new("/a/B.app/Contents/Resources/x")), None);
        assert_eq!(app_bundle(Path::new("/a/B/Contents/MacOS/x")), None);
        assert_eq!(app_bundle(Path::new("x")), None);
    }
}
