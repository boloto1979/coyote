use app_narrator::Claude;

pub fn installed() -> Claude {
    let programs = dirs::home_dir().map(|home| home.join(".local/bin"));
    Claude::installed(programs.into_iter().collect())
}
