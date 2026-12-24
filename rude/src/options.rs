/// Configuration options for the Rude application.
///
/// This struct holds options that customize the behavior of the application.
#[derive(Clone)]
pub struct RudeOptions {
    /// The title of the application window.
    ///
    /// Defaults to `"rude"`.
    pub app_name: String,
}

impl Default for RudeOptions {
    fn default() -> Self {
        Self {
            app_name: "rude".to_string(),
        }
    }
}

impl RudeOptions {
    pub fn basic(app_name: &str) -> Self {
        Self {
            app_name: app_name.to_string(),
        }
    }
}
