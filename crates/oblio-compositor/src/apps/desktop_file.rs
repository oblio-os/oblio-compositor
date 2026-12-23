use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// How to start the app with this id. Its desktop file says that, and every app that's installed has one.
pub fn command(id: &str) -> Result<Command, Box<dyn Error>> {
    // An id is only a name, never a way to a file somewhere else.
    let name = Path::new(id).file_name().filter(|name| *name == id).ok_or("that isn't the id of an app")?;
    let file = Path::new("applications").join(name).with_added_extension("desktop");
    // The first one counts, so you can put your own version of a file before the one of the system.
    let text = folders().into_iter().find_map(|folder| fs::read_to_string(folder.join(&file)).ok());
    let words = words(&text.ok_or("it isn't installed: no such name in /usr/share/applications")?)?;
    let (program, arguments) = words.split_first().ok_or("its desktop file has an empty command")?;
    let mut command = Command::new(program);
    command.args(arguments);
    Ok(command)
}

/// Where apps are, yours first.
fn folders() -> Vec<PathBuf> {
    let set = |name| env::var_os(name).filter(|value| !value.is_empty());
    let yours = set("XDG_DATA_HOME").map(PathBuf::from);
    let yours = yours.or_else(|| Some(PathBuf::from(set("HOME")?).join(".local/share")));
    let all = set("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    yours.into_iter().chain(env::split_paths(&all)).collect()
}

/// The command in a desktop file, word by word.
fn words(text: &str) -> Result<Vec<String>, &'static str> {
    // More groups can follow, with commands for other things than just opening the app.
    let lines = text.lines().map(str::trim).skip_while(|line| *line != "[Desktop Entry]").skip(1);
    let entry: Vec<(&str, &str)> = lines
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim_end(), value.trim_start()))
        .collect();
    let value = |name| entry.iter().find(|(key, _)| *key == name).map(|(_, value)| *value);
    if value("Terminal") == Some("true") {
        return Err("it runs inside a terminal, and that can't be opened like this yet");
    }
    // A backslash is written as two in every value.
    let command = value("Exec").ok_or("its desktop file has no command")?.replace(r"\\", r"\");
    let words = shlex::split(&command).ok_or("the command in its desktop file has a quote too many")?;
    Ok(words.iter().filter_map(|word| without_codes(word)).collect())
}

/// Codes like %u are places for the file or the page to open, and we have none. A word with nothing else in it goes away.
fn without_codes(word: &str) -> Option<String> {
    let mut left = String::new();
    let mut letters = word.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '%' if letters.next() == Some('%') => left.push('%'),
            '%' => {}
            letter => left.push(letter),
        }
    }
    (word.is_empty() || !left.is_empty()).then_some(left)
}

#[cfg(test)]
mod tests {
    use super::{command, words};

    fn exec(command: &str) -> Vec<String> {
        words(&format!("[Desktop Entry]\nName=App\nExec={command}\n")).unwrap()
    }

    #[test]
    fn the_command_comes_without_places_for_files() {
        assert_eq!(exec("konsole"), ["konsole"]);
        assert_eq!(exec("/opt/zen/zen-bin %u"), ["/opt/zen/zen-bin"]);
        assert_eq!(exec("app --file=%f 100%% --name %c"), ["app", "--file=", "100%", "--name"]);
        assert_eq!(exec(r#""/opt/My App/run" "a \\"b\\"" "" %U"#), ["/opt/My App/run", r#"a "b""#, ""]);
    }

    #[test]
    fn only_the_app_itself_counts() {
        let text = "# hi\n[Other]\nExec=no\n[Desktop Entry]\nName[nl]=X\nExec = yes\n[Desktop Action new]\nExec=no\n";
        assert_eq!(words(text).unwrap(), ["yes"]);
        let without = "[Desktop Entry]\nName=App\n[Desktop Action new]\nExec=no\nTerminal=true\n";
        assert_eq!(words(without), Err("its desktop file has no command"));
        assert!(words("[Desktop Entry]\nExec=vim %F\nTerminal=true\n").is_err());
    }

    #[test]
    fn an_id_is_only_a_name() {
        for id in ["", "..", "/bin/sh", "../applications/app", "app/", "no-such-app-anywhere"] {
            assert!(command(id).is_err(), "{id}");
        }
    }
}
