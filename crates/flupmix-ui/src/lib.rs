mod app;
mod mixer_view;
pub mod patchbay;
mod preset_picker;
mod settings_dialog;
mod settings_model;
pub mod theme;
mod widgets;

struct BrandAssets;

impl gpui::AssetSource for BrandAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            "flup-mix.lockup.dark.svg" => {
                include_bytes!("../../../assets/brand/flup-mix.lockup.dark.svg")
            }
            "flup-mix.lockup.light.svg" => {
                include_bytes!("../../../assets/brand/flup-mix.lockup.light.svg")
            }
            _ => return Ok(None),
        };
        Ok(Some(std::borrow::Cow::Borrowed(bytes)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(["flup-mix.lockup.dark.svg", "flup-mix.lockup.light.svg"]
            .into_iter()
            .filter(|asset| asset.starts_with(path))
            .map(Into::into)
            .collect())
    }
}

pub enum TrayEvent {
    Show,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Mixer,
    Patchbay,
}

pub struct UiOptions {
    pub engine: flupmix_core::EngineHandle,
    pub initial: flupmix_core::MixerState,
    pub initial_tab: Tab,
    pub tray: Option<std::sync::mpsc::Receiver<TrayEvent>>,
}

pub fn run(opts: UiOptions) {
    gpui_platform::application()
        .with_assets(BrandAssets)
        .run(move |cx: &mut gpui::App| app::launch(opts, cx));
}
