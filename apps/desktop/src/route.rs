//! Where the user is in the app.

/// Top-level destinations.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    /// The four starting points and recent work.
    Home,
    Projects,
    /// Every intro, motion graphic or thumbnail of one type, with the
    /// projects each is used in and the instructions for that type.
    Assets(Tool),
    Library,
    Templates,
    BrandKit,
    /// Inside a project, showing one mode from the mode bar.
    Project(ProjectMode),
    /// A standalone intro, motion graphic or thumbnail not tied to a project.
    Standalone(Tool),
}

impl Route {
    /// The sidebar destination this screen belongs to: projects under
    /// Projects, standalone tools under their asset type.
    pub fn section(self) -> Route {
        match self {
            Route::Project(_) => Route::Projects,
            Route::Standalone(tool) => Route::Assets(tool),
            route => route,
        }
    }

    /// The name shown in the top bar.
    pub fn title(self) -> &'static str {
        match self {
            Route::Home => "Home",
            Route::Projects => "Projects",
            Route::Assets(tool) => tool.plural(),
            Route::Library => "Library",
            Route::Templates => "Templates",
            Route::BrandKit => "Brand kit",
            Route::Project(_) => "Project",
            Route::Standalone(tool) => tool.label(),
        }
    }
}

/// The project mode bar: Prepare, Edit, Intro, Motion, Thumbnail, Export.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProjectMode {
    Prepare,
    Edit,
    Intro,
    Motion,
    Thumbnail,
    Export,
}

impl ProjectMode {
    pub const ALL: [ProjectMode; 6] = [
        ProjectMode::Prepare,
        ProjectMode::Edit,
        ProjectMode::Intro,
        ProjectMode::Motion,
        ProjectMode::Thumbnail,
        ProjectMode::Export,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ProjectMode::Prepare => "Prepare",
            ProjectMode::Edit => "Edit",
            ProjectMode::Intro => "Intro",
            ProjectMode::Motion => "Motion",
            ProjectMode::Thumbnail => "Thumbnail",
            ProjectMode::Export => "Export",
        }
    }
}

/// Finishing tools that work inside a project or on their own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Intro,
    Motion,
    Thumbnail,
}

impl Tool {
    pub fn label(self) -> &'static str {
        match self {
            Tool::Intro => "Intro",
            Tool::Motion => "Motion graphic",
            Tool::Thumbnail => "Thumbnail",
        }
    }

    /// The name of the sidebar section that holds this type.
    pub fn plural(self) -> &'static str {
        match self {
            Tool::Intro => "Intros",
            Tool::Motion => "Motion graphics",
            Tool::Thumbnail => "Thumbnails",
        }
    }
}

/// Whether a finishing tool is reading a project's transcript and storyline.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Linking {
    Project,
    Standalone,
}

/// The Edit mode's two outcomes for a storyline.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditView {
    /// Export selected moments as a batch, including vertical Shorts.
    Clips,
    /// Open the storyline as a multitrack sequence.
    RoughCut,
}
