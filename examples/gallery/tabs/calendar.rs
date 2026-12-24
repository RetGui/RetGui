use retgui::elements::Calendar;
use retgui_builder::{CalendarBuilder, Component};

pub(super) struct CalendarDemo;

impl Component<Calendar> for CalendarDemo {
    type Message = ();

    fn view(&self) -> Calendar {
        Calendar::new().start_year(1950)
    }

    fn update(&mut self, _: ()) {}
}
