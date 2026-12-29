// The real program, with small scripts in place of the compositor and the shell.

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

/// How a script says how it's doing.
const SAY: &str = "say() { echo $1 > /proc/self/fd/${OBLIO_SESSION_LINE#*:}; }";

/// Put a script here that can be started. Another program writes it, because the system starts nothing that's still open for writing: if we
/// had it open ourselves, whatever another test starts at that moment would have it open for a while too.
fn write_program(path: &Path, script: &str) {
    let mut install = Command::new("install");
    let mut writes = install.args(["-m", "755", "/dev/stdin"]).arg(path).stdin(Stdio::piped()).spawn().unwrap();
    writes.stdin.take().unwrap().write_all(format!("#!/bin/sh\n{script}\n").as_bytes()).unwrap();
    assert!(writes.wait().unwrap().success());
}

/// The same, for one that there is already.
fn copy_program(from: &Path, to: &Path) {
    assert!(Command::new("cp").arg(from).arg(to).status().unwrap().success());
}

/// How often something was started.
fn count(folder: &Path, program: &str) -> usize {
    fs::read_to_string(folder.join(program).with_extension("count")).unwrap_or_default().len()
}

/// Run it with these scripts, in a folder of its own. `$COUNT` in a script is how often it was started.
fn session(name: &str, compositor: &str, shell: Option<&str>) -> (PathBuf, Output) {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_oblio-session"));
    for (program, script) in [("compositor", Some(compositor)), ("shell", shell)] {
        let Some(script) = script else { continue };
        let path = folder.join(program);
        let count = format!("echo >> {program}.count; COUNT=$(wc -l < {program}.count)");
        write_program(&path, &format!("{SAY}\n{count}\n{script}"));
        command.arg(path);
    }
    let output = command.env("XDG_RUNTIME_DIR", &folder).current_dir(&folder).output().unwrap();
    (folder, output)
}

#[test]
fn a_compositor_that_stops_is_started_again_with_the_same_socket() {
    let script =
        r#"echo "$1 $2 $(readlink /proc/self/fd/$3) $QT_WAYLAND_RECONNECT" >> seen; [ $COUNT = 3 ] || kill -9 $$"#;
    let (folder, output) = session("again", script, None);
    assert!(output.status.success());
    let seen = fs::read_to_string(folder.join("seen")).unwrap();
    let seen: Vec<_> = seen.lines().collect();
    assert_eq!(seen.len(), 3);
    assert!(seen[0].starts_with("--socket wayland-1 socket:[") && seen[0].ends_with("] 1"), "{}", seen[0]);
    assert!(seen.iter().all(|line| *line == seen[0]));
}

#[test]
fn closing_the_compositor_ends_it_and_leaves_no_socket() {
    let (folder, output) = session("closed", "ls wayland-1 > there; exit 0", None);
    assert!(output.status.success());
    assert_eq!(fs::read_to_string(folder.join("there")).unwrap(), "wayland-1\n");
    assert!(!folder.join("wayland-1").exists());
}

#[test]
fn a_broken_compositor_doesnt_start_forever() {
    let (folder, output) = session("broken", "exit 1", None);
    assert!(!output.status.success());
    assert_eq!(count(&folder, "compositor"), 5);
}

#[test]
fn a_broken_shell_leaves_the_compositor_alone() {
    let (folder, output) = session("shell", "sleep 1", Some("exit 1"));
    assert!(output.status.success());
    assert_eq!(count(&folder, "shell"), 5);
    assert_eq!(count(&folder, "compositor"), 1);
}

#[test]
fn after_every_broken_update_the_compositor_that_worked_comes_back() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("update");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let session = PathBuf::from(env!("CARGO_BIN_EXE_oblio-session"));
    copy_program(&session.with_file_name("examples").join("works-once"), &folder.join("compositor"));
    copy_program(Path::new("/bin/false"), &folder.join("newer"));
    let output = Command::new(session)
        .arg(folder.join("compositor"))
        .env("XDG_RUNTIME_DIR", &folder)
        .current_dir(&folder)
        .output()
        .unwrap();
    let said = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{said}");
    assert_eq!(said.matches("exit status: 1").count(), 11, "{said}");
    assert_eq!(said.matches("going back").count(), 2, "{said}");
}

#[test]
fn your_own_compositor_goes_first_until_it_doesnt_work_or_is_gone() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("mine");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("own")).unwrap();
    for (program, script) in [
        ("own/compositor", "echo own >> ran; exit 1"),
        // The second time, there's none of your own any more.
        ("compositor", "echo official >> ran; [ -d own ] || exit 0; rm -r own; kill $$"),
    ] {
        write_program(&folder.join(program), script);
    }
    let output = Command::new(env!("CARGO_BIN_EXE_oblio-session"))
        .args(["--mine", "own"])
        .arg(folder.join("compositor"))
        .env("XDG_RUNTIME_DIR", &folder)
        .current_dir(&folder)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8(output.stderr).unwrap());
    assert_eq!(fs::read_to_string(folder.join("ran")).unwrap(), format!("{}official\nofficial\n", "own\n".repeat(5)));
}

/// On a full disk nothing can be written, and `/dev/full` is a file that's always like that.
#[test]
fn a_full_disk_ends_nothing() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("full");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let compositor = folder.join("compositor");
    write_program(&compositor, "echo >> count; [ $(wc -l < count) = 3 ] || exit 1");
    let ended = Command::new(env!("CARGO_BIN_EXE_oblio-session"))
        .arg(&compositor)
        .env("XDG_RUNTIME_DIR", &folder)
        .current_dir(&folder)
        .stderr(fs::OpenOptions::new().write(true).open("/dev/full").unwrap())
        .status()
        .unwrap();
    // It had something to say twice, couldn't, and went on.
    assert!(ended.success(), "{ended}");
    assert_eq!(fs::read_to_string(folder.join("count")).unwrap().len(), 3);
}

#[test]
fn showing_something_and_then_breaking_isnt_working() {
    let (folder, output) = session("shows", "say works; exit 1", None);
    assert!(!output.status.success());
    assert_eq!(count(&folder, "compositor"), 5);
}

#[test]
fn a_compositor_that_only_waited_isnt_the_one_to_go_back_to() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("waits");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let session = PathBuf::from(env!("CARGO_BIN_EXE_oblio-session"));
    // What's in good.sh happens, also when this file isn't there any more.
    copy_program(&session.with_file_name("examples").join("runs-good"), &folder.join("compositor"));
    for (name, script) in [
        ("good.sh", "[ -e newer ] || exit 0; mv newer compositor; say works; sleep 5.2; exit 1"),
        // You're in a text terminal for a while, and when you're back it breaks.
        ("newer", "echo >> newer.count; [ $(wc -l < newer.count) = 1 ] && say waits && sleep 5.2; exit 1"),
    ] {
        write_program(&folder.join(name), &format!("{SAY}\n{script}"));
    }
    let output = Command::new(session)
        .arg(folder.join("compositor"))
        .env("XDG_RUNTIME_DIR", &folder)
        .current_dir(&folder)
        .output()
        .unwrap();
    let said = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{said}");
    assert_eq!(count(&folder, "newer"), 5);
    assert_eq!(said.matches("that worked").count(), 1, "{said}");
}

#[test]
fn a_shell_that_was_given_up_gets_a_new_chance_with_the_next_compositor() {
    // It stays until the shell has had all its tries, however busy the computer is, and then long enough to see one too many.
    let tried = "[ \"$(wc -l < shell.count)\" -ge $((COUNT * 5)) ]";
    let script = format!("for i in $(seq 200); do {tried} && break; sleep 0.05; done; sleep 1; [ $COUNT = 2 ]");
    let (folder, output) = session("chance", &script, Some("exit 1"));
    let said = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{said}");
    assert_eq!([count(&folder, "compositor"), count(&folder, "shell")], [2, 10], "{said}");
}

#[test]
fn the_very_last_try_is_without_the_saved_windows() {
    let script = "[ $COUNT = 1 ] && echo windows > oblio-$2.json; [ ! -e oblio-$2.json ]";
    let (folder, output) = session("windows", script, None);
    assert!(output.status.success());
    assert_eq!(count(&folder, "compositor"), 5);
    // They're not gone.
    assert_eq!(fs::read_to_string(folder.join("oblio-wayland-1.broken.json")).unwrap(), "windows\n");
}

#[test]
fn it_writes_down_how_everything_is_doing() {
    // The real ones do that too, after they said it.
    let hang_up = "eval \"exec ${OBLIO_SESSION_LINE#*:}>&-\"";
    let see = "see() { echo $(cat oblio-session-$PPID/compositor) >> seen; }";
    let script = format!(
        "{see}; sleep 0.2; see; say waits; sleep 0.2; see; say works; {hang_up}; sleep 0.2; see; sleep 5; see; echo $$ >> seen"
    );
    let (folder, _) = session("states", &script, None);
    let seen = fs::read_to_string(folder.join("seen")).unwrap();
    let mut seen: Vec<&str> = seen.lines().collect();
    let process = seen.pop().unwrap();
    // Showing something isn't enough, only when it goes on.
    let words = ["starts", "waits", "waits", "works"].map(|word| format!("{process} {word}"));
    assert_eq!(seen, words);
    // Nothing is left of it.
    let left = fs::read_dir(&folder).unwrap().any(|file| file.unwrap().path().is_dir());
    assert!(!left);
}

#[test]
fn an_app_that_never_stops_talking_doesnt_fill_the_disk() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("talks");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    // 40 MB, in four times.
    write_program(&folder.join("compositor"), "for i in 1 2 3 4; do head -c 10000001 /dev/zero >&2; sleep 1; done");
    let log = folder.join("desktop.log");
    let ended = Command::new(env!("CARGO_BIN_EXE_oblio-session"))
        .arg(folder.join("compositor"))
        .env("XDG_RUNTIME_DIR", &folder)
        .stderr(fs::File::create(&log).unwrap())
        .status()
        .unwrap();
    assert!(ended.success());
    let sizes = ["desktop.log", "desktop.log.old"].map(|name| fs::metadata(folder.join(name)).unwrap().len());
    assert!(sizes.iter().all(|size| *size <= 20_100_000), "{sizes:?}");
    fs::remove_dir_all(folder).unwrap();
}

/// The scripts here say it in their own way. This one does it with the code that the compositor and the shell use.
#[test]
fn it_hears_what_the_real_ones_say() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("says-it");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let session = PathBuf::from(env!("CARGO_BIN_EXE_oblio-session"));
    copy_program(&session.with_file_name("examples").join("says-it"), &folder.join("compositor"));
    let output = Command::new(session)
        .arg(folder.join("compositor"))
        .env("XDG_RUNTIME_DIR", &folder)
        .current_dir(&folder)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8(output.stderr).unwrap());
    assert_eq!(fs::read_to_string(folder.join("heard")).unwrap(), "waits works");
}
