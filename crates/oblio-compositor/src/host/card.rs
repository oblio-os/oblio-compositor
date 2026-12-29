use std::{env, fs, path::Path};

use smithay::{
    backend::{
        allocator::format::FormatSet,
        egl::{self, EGLContext, EGLDevice, EGLDisplay, context::ContextPriority},
        renderer::{ImportDma, gles::GlesRenderer},
    },
    reexports::drm::Device,
};

/// Which drivers can be used to draw: a list of files, one for each driver. Without this, it's every file in these folders, by name.
/// https://github.com/NVIDIA/libglvnd/blob/master/src/EGL/icd_enumeration.md
const DRIVERS: &str = "__EGL_VENDOR_LIBRARY_FILENAMES";
const FOLDERS: [&str; 2] = ["/etc/glvnd/egl_vendor.d", "/usr/share/glvnd/egl_vendor.d"];

/// From now on, we only load the driver of this card, and so does every app that we open. A laptop can have a second card, for games. It
/// sleeps, and an app that only looks around wakes it: that takes more than all the rest together. For us it's memory that nothing uses.
/// Vulkan has its own way to choose, so games still find it.
pub(super) fn load_only_its_driver(card: &impl Device) {
    // You chose something else yourself.
    if [DRIVERS, "__EGL_VENDOR_LIBRARY_DIRS"].iter().any(|name| env::var_os(name).is_some()) {
        return;
    }
    let Ok(driver) = card.get_driver() else { return };
    if let Some(files) = only_mesa(&driver.name().to_string_lossy(), &all_drivers()) {
        // SAFETY: nothing else runs yet that could be reading it.
        unsafe { env::set_var(DRIVERS, files) };
    }
}

/// When a game keeps the card busy, our pictures come first. Not everyone may ask that: only who has the screen.
pub(super) fn first_in_line(display: &EGLDisplay) -> Result<EGLContext, egl::Error> {
    EGLContext::new_with_priority(display, ContextPriority::High).or_else(|error| {
        oblio_say::say!("the graphics card doesn't draw our pictures first: {error}");
        EGLContext::new(display)
    })
}

/// The graphics card that draws. Apps get to know it, so that they can draw on it too.
pub struct Card {
    /// How the system calls it.
    pub number: u64,
    /// The kinds of pictures that it can read.
    pub reads: FormatSet,
}

impl Card {
    #[cfg(test)]
    pub fn pretend(number: u64, reads: FormatSet) -> Self {
        Self { number, reads }
    }

    /// There's none when the processor does the drawing.
    pub(super) fn of(renderer: &GlesRenderer) -> Option<Self> {
        let display = renderer.egl_context().display();
        let device = EGLDevice::device_for_display(display).ok()?;
        let (node, reads) = (device.try_get_render_node().ok()??, renderer.dmabuf_formats());
        (reads.iter().next().is_some()).then(|| Self { number: node.dev_id(), reads })
    }
}

/// Each file, and what's in it.
fn all_drivers() -> Vec<(String, String)> {
    let files = FOLDERS.iter().filter_map(|folder| fs::read_dir(folder).ok()).flatten().flatten();
    let is_driver = |path: &Path| path.extension().is_some_and(|kind| kind == "json");
    let paths = files.map(|file| file.path()).filter(|path| is_driver(path));
    paths.filter_map(|path| Some((path.to_str()?.to_owned(), fs::read_to_string(&path).ok()?))).collect()
}

/// The file of Mesa's driver, when that's the one for this card and there are others too. It's the one for every card, except with NVIDIA's own
/// driver. With that one we still need Mesa, for what the processor draws.
fn only_mesa(driver: &str, all: &[(String, String)]) -> Option<String> {
    let mesa: Vec<&str> =
        all.iter().filter(|(_, text)| text.contains("libEGL_mesa")).map(|(path, _)| &**path).collect();
    (!driver.starts_with("nvidia") && !mesa.is_empty() && mesa.len() < all.len()).then(|| mesa.join(":"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_driver_of_our_card_is_loaded_when_there_are_others_too() {
        let file = |name: &str| {
            let library = format!("{{ \"ICD\": {{ \"library_path\": \"libEGL_{name}.so.0\" }} }}");
            (format!("/drivers/{name}.json"), library)
        };
        let both = [file("nvidia"), file("mesa")];
        for driver in ["amdgpu", "i915", "xe", "nouveau"] {
            assert_eq!(only_mesa(driver, &both).as_deref(), Some("/drivers/mesa.json"));
        }
        let no_need =
            [only_mesa("amdgpu", &both[1..]), only_mesa("nvidia-drm", &both), only_mesa("amdgpu", &both[..1])];
        assert_eq!(no_need, [None, None, None]);
    }
}
