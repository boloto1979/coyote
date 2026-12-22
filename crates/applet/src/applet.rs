use app_core::product;
use cosmic::app::{Core, Task};
use cosmic::iced::platform_specific::shell::wayland::commands::popup::destroy_popup;
use cosmic::iced::{Subscription, window};
use cosmic::widget::{column, icon, mouse_area, text};
use cosmic::{Element, applet};

use crate::reader::{self, Request, Status};

const IDLE_ICON: &[u8] = include_bytes!("../../../assets/images/tray.svg");
const NEWS_ICON: &[u8] = include_bytes!("../../../assets/images/tray-new.svg");

pub struct NewsApplet {
    core: Core,
    status: Status,
    menu: Option<window::Id>,
}

#[derive(Debug, Clone)]
pub enum Message {
    StatusChanged(Status),
    Requested(Request),
    Answered,
    MenuToggled,
    WindowClosed(window::Id),
    Surface(cosmic::surface::Action<Message>),
}

impl NewsApplet {
    fn tooltip(&self) -> String {
        let Status {
            unread, language, ..
        } = self.status;
        if unread == 0 {
            product::NAME.to_owned()
        } else {
            let count = language.count("news.unread", unread as usize);
            format!("{}: {count}", product::NAME)
        }
    }

    fn close_menu(&mut self) -> Task<Message> {
        self.menu.take().map_or_else(Task::none, destroy_popup)
    }

    fn open_menu(&self) -> Task<Message> {
        let Some(parent) = self.core.main_window_id() else {
            return Task::none();
        };
        cosmic::surface::surface_task(cosmic::surface::action::app_popup(
            |_: &Self| Default::default(),
            move |applet: &mut Self| {
                let id = window::Id::unique();
                applet.menu = Some(id);
                applet
                    .core
                    .applet
                    .get_popup_settings(parent, id, None, None, None)
            },
            None,
        ))
    }

    fn menu_item(&self, key: &str, request: Request) -> Element<'_, Message> {
        applet::menu_button(text::body(self.status.language.text(key)))
            .on_press(Message::Requested(request))
            .into()
    }
}

impl cosmic::Application for NewsApplet {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "io.github.boloto1979.Coyote.Applet";

    fn init(core: Core, _flags: ()) -> (Self, Task<Message>) {
        let applet = Self {
            core,
            status: Status::default(),
            menu: None,
        };
        (applet, Task::none())
    }

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        Some(Message::WindowClosed(id))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::StatusChanged(status) => self.status = status,
            Message::Requested(request) => {
                let send = cosmic::task::future(async move {
                    if let Err(error) = reader::send(request).await {
                        eprintln!("request failed: {error}");
                    }
                    Message::Answered
                });
                return Task::batch([self.close_menu(), send]);
            }
            Message::Answered => {}
            Message::MenuToggled if self.menu.is_some() => return self.close_menu(),
            Message::MenuToggled => return self.open_menu(),
            Message::WindowClosed(id) => {
                if self.menu == Some(id) {
                    self.menu = None;
                }
            }
            Message::Surface(action) => {
                return cosmic::task::message(cosmic::Action::Surface(action));
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let source = if self.status.unread > 0 {
            NEWS_ICON
        } else {
            IDLE_ICON
        };
        let button = self
            .core
            .applet
            .icon_button_from_handle(icon::from_svg_bytes(source).symbolic(true))
            .on_press(Message::Requested(Request::Toggle));
        let content = self.core.applet.applet_tooltip(
            mouse_area(button).on_right_press(Message::MenuToggled),
            self.tooltip(),
            self.menu.is_some(),
            Message::Surface,
            None,
        );
        self.core.applet.autosize_window(content).into()
    }

    fn view_window(&self, id: window::Id) -> Element<'_, Message> {
        if self.menu != Some(id) {
            return text::body("").into();
        }
        let mut items = column::with_capacity(3)
            .padding([8, 0])
            .push(self.menu_item("tray.open", Request::Toggle));
        if self.status.running {
            items = items
                .push(self.menu_item("tray.refresh", Request::Refresh))
                .push(self.menu_item("tray.quit", Request::Quit));
        }
        self.core.applet.popup_container(items).into()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::run(reader::statuses).map(Message::StatusChanged)
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(applet::style())
    }
}
