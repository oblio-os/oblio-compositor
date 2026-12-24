// The real program, with small scripts in place of the compositor and the shell.

use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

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
        fs::write(&path, format!("#!/bin/sh\n{count}\n{script}\n")).unwrap();
        Command::new("chmod").arg("+x").arg(&path).status().unwrap();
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
    assert_eq!(fs::read_to_string(folder.join("compositor.count")).unwrap().len(), 5);
}

#[test]
fn a_broken_shell_leaves_the_compositor_alone() {
    let (folder, output) = session("shell", "sleep 1", Some("exit 1"));
    assert!(output.status.success());
    assert_eq!(fs::read_to_string(folder.join("shell.count")).unwrap().len(), 5);
    assert_eq!(fs::read_to_string(folder.join("compositor.count")).unwrap().len(), 1);
}

#[test]
fn after_every_broken_update_the_compositor_that_worked_comes_back() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("update");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let session = PathBuf::from(env!("CARGO_BIN_EXE_oblio-session"));
    fs::copy(session.with_file_name("examples").join("works-once"), folder.join("compositor")).unwrap();
    fs::copy("/bin/false", folder.join("newer")).unwrap();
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
        fs::write(folder.join(program), format!("#!/bin/sh\n{script}\n")).unwrap();
        Command::new("chmod").arg("+x").arg(folder.join(program)).status().unwrap();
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
