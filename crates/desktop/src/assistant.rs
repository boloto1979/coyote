use app_core::{AssistantChoice, product};
use app_narrator::{Assistant, Locations};

pub fn chosen(choice: AssistantChoice) -> Assistant {
    Assistant::installed(choice, &locations())
}

pub fn installed() -> Vec<AssistantChoice> {
    let locations = locations();
    AssistantChoice::ALL
        .into_iter()
        .filter(|choice| Assistant::installed(*choice, &locations).is_installed())
        .collect()
}

fn locations() -> Locations {
    let home = dirs::home_dir().unwrap_or_default();
    Locations {
        programs: vec![home.join(".local/bin")],
        workspace: dirs::data_dir()
            .unwrap_or_default()
            .join(product::SLUG)
            .join("assistant"),
        antigravity_data: home.join(".gemini/antigravity-cli"),
    }
}
