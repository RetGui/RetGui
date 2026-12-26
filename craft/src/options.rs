/// Configuration options for the Craft application.
///
/// This struct holds options that customize the behavior of the application.
#[derive(Clone)]
pub struct CraftOptions {
    /// The title of the application window.
    ///
    /// Defaults to `"craft"`.
    pub app_name: String,
}

impl Default for CraftOptions {
    fn default() -> Self {
        Self {
            app_name: "craft".to_string(),
        }
    }
}

impl CraftOptions {
    pub fn basic(app_name: &str) -> Self {
        Self {
            app_name: app_name.to_string(),
        }
    }
}
