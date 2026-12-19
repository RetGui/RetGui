use std::rc::Rc;

use winit::window::Theme;

use crate::app::{ELEMENTS, MATERIAL_THEME};
use crate::elements::ElementIdMap;

use super::{MaterialTheme, scope};

#[derive(Default)]
pub(crate) struct GlobalTheme {
    current: Rc<MaterialTheme>,
    active: bool,
    pending: bool,
    system: Option<(Rc<MaterialTheme>, Rc<MaterialTheme>)>,
    dark: bool,
}

impl GlobalTheme {
    fn install(&mut self, theme: Rc<MaterialTheme>) {
        if !self.active || !Rc::ptr_eq(&self.current, &theme) {
            self.current = theme;
            self.active = true;
            self.pending = true;
        }
    }
}

impl MaterialTheme {
    /// Reads the current application theme on RetGui's UI thread.
    pub fn global() -> Rc<Self> {
        MATERIAL_THEME.with_borrow(|state| state.current.clone())
    }

    /// Applies the same theme to every widget, including widgets created later.
    pub fn set_global(theme: impl Into<Rc<Self>>) {
        MATERIAL_THEME.with_borrow_mut(|state| {
            state.system = None;
            state.install(theme.into());
        });
        flush();
    }

    /// Edits the current theme and refreshes all windows. The first edit starts
    /// from the Material light defaults. In system mode it edits the active palette.
    pub fn update_global(edit: impl FnOnce(&mut Self)) {
        let mut theme = Self::global();
        edit(Rc::make_mut(&mut theme));
        MATERIAL_THEME.with_borrow_mut(|state| {
            if let Some((light, dark)) = &mut state.system {
                let active = if state.dark { dark } else { light };
                *active = theme.clone();
            }
            state.install(theme);
        });
        flush();
    }

    /// Uses the platform's appearance preference for the application. Falls back to light.
    pub fn follow_system(light: impl Into<Rc<Self>>, dark: impl Into<Rc<Self>>) {
        let (light, dark) = (light.into(), dark.into());
        MATERIAL_THEME.with_borrow_mut(|state| {
            let active = if state.dark { &dark } else { &light };
            state.install(active.clone());
            state.system = Some((light, dark));
        });
        flush();
    }

    pub(crate) fn active() -> Option<Rc<Self>> {
        MATERIAL_THEME
            .try_with(|state| {
                let state = state.borrow();
                state.active.then(|| state.current.clone())
            })
            .ok()
            .flatten()
    }
}

pub(crate) fn system_changed(appearance: Theme) {
    MATERIAL_THEME.with_borrow_mut(|state| {
        state.dark = appearance == Theme::Dark;
        if let Some((light, dark)) = &state.system {
            state.install(if state.dark { dark.clone() } else { light.clone() });
        }
    });
    flush();
}

pub(crate) fn flush() {
    if !MATERIAL_THEME.with_borrow(|state| state.pending) {
        return;
    }
    let elements = ELEMENTS.with_borrow(ElementIdMap::live_elements);
    // A widget can change the theme from its own callback. Finish that refresh
    // at the event loop boundary, once the caller has released its widget.
    if elements.iter().any(|element| element.try_borrow_mut().is_err()) {
        return;
    }
    MATERIAL_THEME.with_borrow_mut(|state| state.pending = false);
    for element in elements {
        scope::refresh_widget(&mut *element.borrow_mut());
    }
}
