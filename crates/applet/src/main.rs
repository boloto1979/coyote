mod applet;
mod reader;

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<applet::NewsApplet>(())
}
