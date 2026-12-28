use std::{env, ffi::CStr, fs, path::Path};

use smithay::backend::{
    allocator::format::FormatSet,
    egl::{EGLDevice, ffi::egl},
    renderer::{ImportDma, gles::GlesRenderer},
};

/// Which drivers an app can draw with: a list of files, one for each driver. Without this, it's every file in these folders, by name.
/// https://github.com/NVIDIA/libglvnd/blob/master/src/EGL/icd_enumeration.md
const DRIVERS: &str = "__EGL_VENDOR_LIBRARY_FILENAMES";
const FOLDERS: [&str; 2] = ["/etc/glvnd/egl_vendor.d", "/usr/share/glvnd/egl_vendor.d"];

/// The graphics card that draws. Apps get to know it, so that they can draw on it too.
pub struct Card {
    /// How the system calls it.
    pub number: u64,
    /// The kinds of pictures that it can read.
    pub reads: FormatSet,
    /// The only file that apps need of those, if there are more.
    drivers: Option<String>,
}

impl Card {
    #[cfg(test)]
    pub fn pretend(number: u64, reads: FormatSet) -> Self {
        Self { number, reads, drivers: None }
    }

    /// There's none when the processor does the drawing.
    pub(super) fn of(renderer: &GlesRenderer) -> Option<Self> {
        let display = renderer.egl_context().display();
        let device = EGLDevice::device_for_display(display).ok()?;
        let (node, reads) = (device.try_get_render_node().ok()??, renderer.dmabuf_formats());
        // SAFETY: the display is still open, and what it returns is text that stays as long as that.
        let maker = unsafe {
            let maker = egl::QueryString(display.get_display_handle().handle, egl::VENDOR as i32);
            (!maker.is_null()).then(|| CStr::from_ptr(maker).to_string_lossy().into_owned())
        };
        let drivers = maker.and_then(|maker| only_mesa(&maker, &all_drivers()));
        (reads.iter().next().is_some()).then(|| Self { number: node.dev_id(), reads, drivers })
    }

    /// What an app hears when it starts, so that it stays on this card. A laptop can have a second one, for games. It sleeps, and an app that
    /// only looks around wakes it: that takes more than all the rest together. Vulkan has its own way to choose, so games still find it.
    pub fn for_apps(&self) -> Option<(&'static str, String)> {
        // You chose something else yourself.
        let chosen = [DRIVERS, "__EGL_VENDOR_LIBRARY_DIRS"].iter().any(|name| env::var_os(name).is_some());
        Some((DRIVERS, self.drivers.clone().filter(|_| !chosen)?))
    }
}

/// Each file, and what's in it.
fn all_drivers() -> Vec<(String, String)> {
    let files = FOLDERS.iter().filter_map(|folder| fs::read_dir(folder).ok()).flatten().flatten();
    let is_driver = |path: &Path| path.extension().is_some_and(|kind| kind == "json");
    let paths = files.map(|file| file.path()).filter(|path| is_driver(path));
    paths.filter_map(|path| Some((path.to_str()?.to_owned(), fs::read_to_string(&path).ok()?))).collect()
}

/// The file of Mesa's driver, when that's the one we draw with and there are others too. It's the driver of every card, except for NVIDIA's
/// own. With that one apps still need Mesa, for what the processor draws.
fn only_mesa(maker: &str, all: &[(String, String)]) -> Option<String> {
    let mesa: Vec<&str> =
        all.iter().filter(|(_, text)| text.contains("libEGL_mesa")).map(|(path, _)| &**path).collect();
    (maker.starts_with("Mesa") && !mesa.is_empty() && mesa.len() < all.len()).then(|| mesa.join(":"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_only_hear_of_the_driver_when_there_are_others_too() {
        let file = |name: &str| {
            let library = format!("{{ \"ICD\": {{ \"library_path\": \"libEGL_{name}.so.0\" }} }}");
            (format!("/drivers/{name}.json"), library)
        };
        let both = [file("nvidia"), file("mesa")];
        assert_eq!(only_mesa("Mesa Project", &both).as_deref(), Some("/drivers/mesa.json"));
        let no_need =
            [only_mesa("Mesa Project", &both[1..]), only_mesa("NVIDIA", &both), only_mesa("Mesa Project", &both[..1])];
        assert_eq!(no_need, [None, None, None]);
    }
}
