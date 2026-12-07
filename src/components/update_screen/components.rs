use std::rc::Rc;
use ratatui::layout::{Constraint, Direction, Flex::SpaceAround, Layout, Rect};










pub fn update_screen_help(update_screen_help_area : Rect,update_help : Vec<&str>)-> Rc<[Rect]> {

   

    let update_screen_help_constraints : Vec<Constraint>=update_help.iter()
        .map(|item| Constraint::Length(item.len() as u16)).collect();


    let update_screen_help = Layout::default()
        .direction(Direction::Horizontal)
        .flex(SpaceAround)
        .constraints(update_screen_help_constraints)
        .split(update_screen_help_area);

    return  update_screen_help;
    
}