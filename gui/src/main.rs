mod board_widget {
    use iced::advanced::layout::{Layout, Node};
    use iced::advanced::renderer::Style;
    use iced::advanced::widget::{Tree, Widget};
    use iced::advanced::{layout, renderer};
    use iced::mouse::Cursor;
    use iced::Color;
    use iced::{Border, Element, Length, Rectangle, Shadow, Size};

    use ajedrez::Position as AjedrezChessBoard;

    pub struct Board<'a> {
        width: f32,
        height: f32,
        _marker: std::marker::PhantomData<&'a AjedrezChessBoard>,
    }

    impl<'a> Board<'a> {
        pub fn new(_board: &'a AjedrezChessBoard) -> Self {
            Board {
                width: 400.0,
                height: 400.0,
                _marker: std::marker::PhantomData,
            }
        }
    }

    impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Board<'_>
    where
        Renderer: renderer::Renderer,
    {
        fn size(&self) -> Size<Length> {
            Size {
                width: Length::Fill,
                height: Length::Fill,
            }
        }

        fn layout(&self, _tree: &mut Tree, _renderer: &Renderer, _limits: &layout::Limits) -> Node {
            Node::new(Size::new(self.width, self.height))
        }

        fn draw(
            &self,
            _tree: &Tree,
            renderer: &mut Renderer,
            _theme: &Theme,
            _style: &Style,
            layout: Layout,
            _cursor: Cursor,
            _viewport: &Rectangle,
        ) {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: Border::default(),
                    shadow: Shadow::default(),
                },
                Color::BLACK,
            );
        }
    }

    impl<'a, Message, Theme, Renderer> From<Board<'a>> for Element<'a, Message, Theme, Renderer>
    where
        Renderer: renderer::Renderer,
    {
        fn from(board: Board) -> Element<Message, Theme, Renderer> {
            Element::new(board)
        }
    }
}

use ajedrez::Position as AjedrezChessBoard;
use iced::widget::{column, container, text};
use iced::Alignment;
use iced::{Element, Length, Sandbox, Settings};

#[derive(Debug, Clone, Copy)]
enum Message {}

struct Chess {
    board: AjedrezChessBoard,
}

impl Chess {
    pub fn new() -> Self {
        Chess {
            board: AjedrezChessBoard::initial(),
        }
    }
}

impl Sandbox for Chess {
    type Message = Message;

    fn new() -> Self {
        Chess::new()
    }

    fn title(&self) -> String {
        String::from("Ajedrez")
    }

    fn update(&mut self, _message: Self::Message) {
        println!("update")
    }

    fn view(&self) -> Element<'_, Message> {
        let content = column![
            board_widget::Board::new(&self.board),
            text("The chess status here ...".to_string()),
        ]
        .padding(20)
        .spacing(20)
        .max_width(500)
        .align_items(Alignment::Center);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .into()
    }
}

pub fn main() -> iced::Result {
    Chess::run(Settings {
        antialiasing: true,
        ..Settings::default()
    })
}
