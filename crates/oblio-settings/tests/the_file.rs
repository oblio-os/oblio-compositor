// The file itself, in a folder of its own. Yours is never touched: a test can't even find it.

use std::{fs, os::unix::fs::symlink, path::PathBuf};

use oblio_settings::{Arrangement, DEFAULT, News, Settings, SettingsFile};

/// An empty folder, and the settings file that isn't there yet.
fn new(name: &str) -> (PathBuf, PathBuf, SettingsFile) {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("settings").join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("desktop-settings.toml");
    (folder, path.clone(), SettingsFile::at(path))
}

fn title_bars(file: &SettingsFile) -> Option<bool> {
    Some(file.read(&Settings::default(), &Arrangement::default()).0?.1.title_bars)
}

#[test]
fn the_first_time_you_get_one_with_everything_in_it() {
    let (folder, path, _) = new("first");
    // Its folder isn't there either.
    let file = SettingsFile::at(folder.join("deep/inside/desktop-settings.toml"));
    file.bring_up_to_date().unwrap();
    assert_eq!(fs::read_to_string(folder.join("deep/inside/desktop-settings.toml")).unwrap(), DEFAULT);
    assert!(!path.exists());
}

#[test]
fn starting_adds_whats_missing_and_leaves_a_broken_file_alone() {
    let (_, path, file) = new("starting");
    fs::write(&path, "[windows]\nborder_width = 4 # thick!\n").unwrap();
    file.bring_up_to_date().unwrap();
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("[windows]\nborder_width = 4 # thick!\n") && text.contains("[shortcuts]"));

    let broken = "[windows\nborder_width = 4\n";
    fs::write(&path, broken).unwrap();
    file.bring_up_to_date().unwrap();
    assert!(file.save_title_bars(true).is_err() && file.save_app_title_bar("foot", true).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), broken);
}

#[test]
fn what_we_save_is_what_we_read_and_nothing_else_is_left() {
    let (folder, _, file) = new("save");
    assert_eq!(title_bars(&file), None);
    file.save_title_bars(true).unwrap();
    file.save_app_title_bar("foot", false).unwrap();
    let (_, arranged) = file.read(&Settings::default(), &Arrangement::default()).0.unwrap();
    assert!(arranged.title_bars && arranged.title_bars_of_apps == [("foot".into(), false)].into());
    assert_eq!(fs::read_dir(folder).unwrap().count(), 1);
}

#[test]
fn a_file_that_isnt_there_or_isnt_text_is_a_mistake_and_changes_nothing() {
    let (_, path, file) = new("unreadable");
    let read = || file.read(&Settings::default(), &Arrangement::default());
    let is_one_mistake = || matches!(read(), (None, mistakes) if mistakes.len() == 1 && mistakes[0].line.is_none());
    assert!(is_one_mistake());
    fs::write(&path, [0xFF, 0xFE, 0x00]).unwrap();
    assert!(is_one_mistake() && file.bring_up_to_date().is_err() && file.save_title_bars(true).is_err());
    assert_eq!(fs::read(&path).unwrap(), [0xFF, 0xFE, 0x00]);
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(is_one_mistake() && file.bring_up_to_date().is_err());
}

#[test]
fn a_link_stays_a_link_also_when_the_real_file_is_gone() {
    let (folder, path, file) = new("link");
    symlink("mine/real.toml", &path).unwrap();
    for _ in 0..2 {
        file.save_title_bars(true).unwrap();
        assert!(path.is_symlink() && folder.join("mine/real.toml").is_file());
        assert_eq!(title_bars(&file), Some(true));
        fs::remove_file(folder.join("mine/real.toml")).unwrap();
    }
}

fn heard(news: &News) -> bool {
    news.is_about_settings()
}

#[test]
fn you_hear_every_way_of_saving_and_nothing_else() {
    let (folder, path, file) = new("news");
    fs::write(&path, DEFAULT).unwrap();
    let news = file.watch().unwrap();
    assert!(!heard(&news));
    // Most editors put a new one in its place, and some write in the old one.
    fs::write(folder.join("new"), "").unwrap();
    assert!(!heard(&news));
    fs::rename(folder.join("new"), &path).unwrap();
    assert!(heard(&news) && !heard(&news));
    fs::write(&path, "[bar]\n").unwrap();
    assert!(heard(&news));
    file.save_title_bars(true).unwrap();
    assert!(heard(&news));
    fs::write(folder.join("desktop-settings.toml~"), "").unwrap();
    assert!(!heard(&news));
}

#[test]
fn you_hear_a_file_behind_a_link_too() {
    let (folder, path, file) = new("news-link");
    fs::create_dir(folder.join("mine")).unwrap();
    fs::write(folder.join("mine/real.toml"), DEFAULT).unwrap();
    symlink("mine/real.toml", &path).unwrap();
    let news = file.watch().unwrap();
    fs::write(folder.join("mine/real.toml"), "[bar]\n").unwrap();
    assert!(heard(&news));
    fs::write(folder.join("mine/other.toml"), "").unwrap();
    assert!(!heard(&news));
}
