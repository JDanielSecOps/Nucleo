use std::rc::Rc;
use ratatui::{Frame, layout::{Constraint, Direction, Flex::SpaceAround, Layout, Rect}};





pub  fn update_screen_layout(frame: &mut Frame)-> Rc<[Rect]>{


    let layout =Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![
            Constraint::Percentage(13),
            Constraint::Percentage(80),
            Constraint::Percentage(5)
        ])
        .split(frame.area());

    return layout;
}




pub fn update_screen_help(note_screen_help_area : Rect)-> Rc<[Rect]> {

    let note_help = vec!["New : Ctrl + N","View : Enter",];

    let update_screen_help_constraints : Vec<Constraint>=note_help.iter()
        .map(|item| Constraint::Length(item.len() as u16)).collect();


    let update_screen_help = Layout::default()
        .direction(Direction::Horizontal)
        .flex(SpaceAround)
        .constraints(update_screen_help_constraints)
        .split(note_screen_help_area);

    return  update_screen_help;
}