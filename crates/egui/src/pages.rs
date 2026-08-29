pub(crate) mod home;
pub(crate) mod library;
pub(crate) mod settings;

#[derive(Default)]
pub(crate) struct Pages {
    pub(crate) home: home::Home,
    pub(crate) library: library::Library,
    pub(crate) settings: settings::Settings,
}

#[derive(PartialEq, Default)]
pub(crate) enum Current {
    #[default]
    Home,
    Library,
    Settings,
}
