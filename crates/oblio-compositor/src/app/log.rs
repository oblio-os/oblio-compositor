use std::{
    cell::RefCell,
    collections::HashMap,
    env,
    error::Error,
    ffi::OsString,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    rc::Rc,
};

use oblio_world::{Event, State, World};
use serde::Serialize;

/// How much goes in one file, in bytes. That's thousands of actions.
const FULL: usize = 1 << 20;
/// How many files there are at most, with the ones from before a restart.
const FILES: usize = 4;

/// Everything that happens to the world, written down just before it happens. After a crash or a freeze, it says how you got there, and it
/// can happen again in a test: `LOG=<file> cargo test it_happens_again -- --nocapture`.
///
/// What you type never gets here, and names of apps and windows are only a number. It's in a folder in the computer's memory, that the
/// system throws away when you log out.
///
/// The first line of a file is how everything was then. Every line after it is an event, or a note about
/// something else, with a # before it.
pub struct Log(RefCell<Writing>);

struct Writing {
    file: PathBuf,
    now: Option<File>,
    /// How much is in it.
    size: usize,
    names: Names,
    /// Something went wrong. The desktop goes on without it.
    failed: bool,
}

/// What stands for each name in this file. The same name always gets the same number, because two windows with one title are something
/// else than two titles.
#[derive(Default)]
struct Names(RefCell<HashMap<String, usize>>);

impl Names {
    fn hide(&self, name: &str) -> String {
        // An app without a name is different from all others.
        if name.is_empty() {
            return String::new();
        }
        let mut numbers = self.0.borrow_mut();
        let next = numbers.len() + 1;
        format!("name {}", numbers.entry(name.to_owned()).or_insert(next))
    }
}

impl Log {
    pub(super) fn of(socket: &str) -> Result<Self, Box<dyn Error>> {
        let folder = env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR isn't set")?;
        Ok(Self::in_file(Path::new(&folder).join(format!("oblio-{socket}.log"))))
    }

    pub fn in_file(file: PathBuf) -> Self {
        Self(RefCell::new(Writing { file, now: None, size: 0, names: Names::default(), failed: false }))
    }

    /// From now on it hears everything that happens.
    pub(super) fn listen_to(self: &Rc<Self>, world: &mut World) {
        let log = self.clone();
        world.listen(Rc::new(move |event: &Event, before| {
            log.write(before, |names| line(&event.clone().with_names(&|name| names.hide(name))));
        }));
    }

    /// Something that doesn't change the world.
    pub(super) fn note(&self, note: &str, now: &State) {
        self.write(now, |_| Ok(format!("# {note}\n")));
    }

    fn write(&self, now: &State, line: impl FnOnce(&Names) -> io::Result<String>) {
        let mut writing = self.0.borrow_mut();
        if !writing.failed
            && let Err(error) = writing.write(now, line)
        {
            oblio_say::say!("can't write down what happens: {error}");
            writing.failed = true;
        }
    }
}

impl Writing {
    fn write(&mut self, now: &State, line: impl FnOnce(&Names) -> io::Result<String>) -> io::Result<()> {
        if self.now.is_none() || self.size >= FULL {
            self.start(now)?;
        }
        let line = line(&self.names)?;
        self.add(&line)
    }

    /// The next file, with how everything is now. The older ones move up, and the oldest is gone.
    fn start(&mut self, state: &State) -> io::Result<()> {
        for older in (1..FILES).rev() {
            match fs::rename(older_file(&self.file, older - 1), older_file(&self.file, older)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        (self.now, self.size, self.names) = (Some(File::create(&self.file)?), 0, Names::default());
        let state = line(&state.clone().with_names(&|name| self.names.hide(name)))?;
        self.add(&state)
    }

    /// At once, and not later with more of them: later may never come.
    fn add(&mut self, line: &str) -> io::Result<()> {
        self.size += line.len();
        self.now.as_mut().map_or(Ok(()), |file| file.write_all(line.as_bytes()))
    }
}

fn line(what: &(impl Serialize + ?Sized)) -> io::Result<String> {
    Ok(serde_json::to_string(what)? + "\n")
}

/// 0 is the one that we write in, and 1 the one before that.
fn older_file(file: &Path, older: usize) -> PathBuf {
    let mut name = OsString::from(file);
    if older > 0 {
        name.push(format!(".{older}"));
    }
    name.into()
}

#[cfg(test)]
pub mod tests {
    use oblio_world::{Action, DesktopNumber};

    use super::*;

    /// Everything in this file happens again. `each` hears it before it does.
    pub fn play(file: &Path, mut each: impl FnMut(&str, &World)) -> World {
        let text = fs::read_to_string(file).unwrap();
        let mut lines = text.lines();
        let mut world = World::of(serde_json::from_str(lines.next().unwrap()).unwrap());
        for line in lines {
            each(line, &world);
            if line.starts_with('#') {
                continue;
            }
            match serde_json::from_str(line) {
                Ok(event) => world.happens(event),
                // We can be stopped in the middle of the last one.
                Err(error) => assert!(!text.ends_with(&format!("{line}\n")) && text.ends_with(line), "{line}: {error}"),
            }
        }
        world
    }

    /// Everything there is to know, without names.
    pub fn as_text(state: &State) -> String {
        serde_json::to_string(&state.clone().with_names(&|_| String::new())).unwrap()
    }

    fn new_log(test: &str) -> (PathBuf, Rc<Log>, World) {
        let folder = env::temp_dir().join(format!("oblio-tests-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let (file, mut world) = (folder.join("oblio.log"), World::new());
        let log = Rc::new(Log::in_file(file.clone()));
        log.listen_to(&mut world);
        (file, log, world)
    }

    #[test]
    #[expect(clippy::print_stdout, reason = "it's for whoever runs this test")]
    fn it_happens_again() {
        let Some(file) = env::var_os("LOG") else { return };
        let world = play(Path::new(&file), |line, world| {
            let on_screen = world.on_screen().into_iter().map(|id| (id, world.shape(id), world.place(id)));
            println!("{:?}\n{line}", on_screen.collect::<Vec<_>>());
        });
        println!("and then you use {:?} on {:?}", world.last_used(), world.desktop());
    }

    #[test]
    fn there_are_never_more_than_a_few_files_and_each_can_happen_again() {
        let (file, _, mut world) = new_log("files");
        let (one, two) = (world.create(1), world.create(1));
        [one, two].into_iter().for_each(|id| _ = world.open(id, (0.0, 0.0), false));
        let mut ends = Vec::new();
        let mut size = 0;
        for step in 0..260_000 {
            let last = world.clone();
            world.act(if step % 3 == 0 { Action::GoTo(DesktopNumber(1 + step % 5)) } else { Action::SwitchTiled(one) });
            let now = fs::metadata(&file).unwrap().len();
            if now < size {
                ends.push(as_text(&last));
            }
            size = now;
        }
        assert!(ends.len() > FILES, "{}", ends.len());
        ends.push(as_text(&world));
        ends.reverse();
        for (older, end) in ends.iter().take(FILES).enumerate() {
            let file = older_file(&file, older);
            assert!(fs::metadata(&file).unwrap().len() < FULL as u64 + 100_000);
            assert_eq!(as_text(&play(&file, |_, _| {})), *end, "{}", file.display());
        }
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), FILES);
        fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn the_last_one_is_there_even_when_it_never_ended() {
        let (file, log, mut world) = new_log("half");
        let id = world.create(1);
        let before = as_text(&world);
        // Something in between that isn't about the world.
        log.note("Open(Browser)", &world);
        world.open(id, (0.0, 0.0), false);
        let text = fs::read_to_string(&file).unwrap();
        fs::write(&file, &text[..text.len() - 5]).unwrap();
        assert_eq!(as_text(&play(&file, |_, _| {})), before);
        fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn without_a_place_for_it_everything_goes_on() {
        let mut world = World::new();
        Rc::new(Log::in_file("/no/such/folder/oblio.log".into())).listen_to(&mut world);
        world.act(Action::GoTo(DesktopNumber(2)));
        assert_eq!(world.desktop(), DesktopNumber(2));
    }
}
