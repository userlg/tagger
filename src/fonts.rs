use std::path::PathBuf;

/// Where a font file lives on Windows.
enum Folder {
    /// Fonts installed by the user (`%LOCALAPPDATA%\Microsoft\Windows\Fonts`).
    User,
    /// Fonts shipped with Windows (`C:\Windows\Fonts`).
    System,
}

struct Candidate {
    name: &'static str,
    folder: Folder,
    file: &'static str,
    /// Weight for variable fonts; `None` for static fonts.
    weight: Option<f32>,
}

/// Order matters: the first available font is the default.
/// Fonts that are not installed are skipped, so adding one here is always safe.
const CANDIDATES: [Candidate; 10] = [
    Candidate { name: "montserrat", folder: Folder::User, file: "Montserrat-VariableFont_wght.ttf", weight: Some(600.0) },
    Candidate { name: "poppins", folder: Folder::User, file: "Poppins-Regular.ttf", weight: None },
    Candidate { name: "bahnschrift", folder: Folder::System, file: "bahnschrift.ttf", weight: Some(600.0) },
    Candidate { name: "segoe", folder: Folder::System, file: "seguisb.ttf", weight: None },
    Candidate { name: "segoe-black", folder: Folder::System, file: "seguibl.ttf", weight: None },
    Candidate { name: "inter-tight", folder: Folder::User, file: "InterTight-Light.ttf", weight: None },
    Candidate { name: "roboto", folder: Folder::User, file: "Roboto-Regular.ttf", weight: None },
    Candidate { name: "space-mono", folder: Folder::User, file: "SpaceMono-Bold.ttf", weight: None },
    Candidate { name: "georgia", folder: Folder::System, file: "georgiab.ttf", weight: None },
    Candidate { name: "arial", folder: Folder::System, file: "arialbd.ttf", weight: None },
];

pub struct FontChoice {
    pub name: &'static str,
    pub path: PathBuf,
    pub weight: Option<f32>,
}

/// Fonts from the candidate list that exist on this machine.
pub fn available() -> Vec<FontChoice> {
    let user_folder = std::env::var_os("LOCALAPPDATA")
        .map(|folder| PathBuf::from(folder).join(r"Microsoft\Windows\Fonts"));
    let system_folder = PathBuf::from(r"C:\Windows\Fonts");

    CANDIDATES
        .iter()
        .filter_map(|candidate| {
            let folder = match candidate.folder {
                Folder::User => user_folder.clone()?,
                Folder::System => system_folder.clone(),
            };
            let path = folder.join(candidate.file);
            path.exists().then(|| FontChoice {
                name: candidate.name,
                path,
                weight: candidate.weight,
            })
        })
        .collect()
}
