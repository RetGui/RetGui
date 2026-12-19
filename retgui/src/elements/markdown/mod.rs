use std::path::PathBuf;
use std::str::FromStr;

use pulldown_cmark::{Event, HeadingLevel, Tag, TagEnd};

use retgui_primitives::brush::Brush;

use retgui_resource_manager::ResourceId;

use crate::elements::{CodeEditor, Container, DynElement, Element, Image, Text, TextArea};
use crate::style::{Display, FlexDirection, FontStyle, FontWeight, TextStyleProperty, Unit};
use crate::text::RangedStyles;
use crate::{Color, pct, px, rgb};

struct StyledText {
    pub text: String,
    pub style: RangedStyles,
}

impl StyledText {
    pub fn new() -> Self {
        StyledText {
            text: String::new(),
            style: RangedStyles::default(),
        }
    }
}

struct MarkdownRenderer<'a> {
    element_stack: Vec<DynElement>,
    list_ids: Vec<Option<u64>>,
    styled_text: StyledText,
    bold: Option<usize>,
    font_size: Option<usize>,
    italic: Option<usize>,
    link: Option<(usize, String)>,
    code_block_kind: Option<pulldown_cmark::CodeBlockKind<'a>>,
}

impl<'a> MarkdownRenderer<'a> {
    pub fn new() -> Self {
        let root = Container::new();
        root.set_display(Display::Block);
        MarkdownRenderer {
            element_stack: vec![root.as_dyn_element()],
            list_ids: Vec::new(),
            styled_text: StyledText {
                text: String::new(),
                style: RangedStyles::default(),
            },
            bold: None,
            font_size: None,
            italic: None,
            link: None,
            code_block_kind: None,
        }
    }

    pub fn push(&mut self, component_specification: DynElement) {
        self.current_element().push_child(component_specification);
    }

    pub fn push_list_id(&mut self, id: Option<u64>) {
        self.list_ids.push(id);
    }

    pub fn pop_list_id(&mut self) -> Option<u64> {
        self.list_ids.pop().expect("List IDs stack should not be empty")
    }

    pub fn list_id(&self) -> Option<u64> {
        *self.list_ids.last().expect("List IDs stack should not be empty")
    }

    pub fn push_container(&mut self, container: DynElement) {
        self.element_stack.push(container);
    }

    pub fn pop_container(&mut self) {
        let container = self.element_stack.pop().expect("Element stack should not be empty");
        self.push(container);
    }

    pub fn current_element(&self) -> &DynElement {
        self.element_stack.last().expect("Element stack should not be empty")
    }

    pub fn push_text(&mut self, text: &str) {
        self.styled_text.text.push_str(text);
    }

    pub fn push_rich_text(&mut self, text_area: Option<TextArea>) {
        if self.styled_text.text.is_empty() {
            return;
        }

        let text = if let Some(text_area) = text_area {
            text_area.set_text(&self.styled_text.text);
            text_area
        } else {
            let text_area = TextArea::new(&self.styled_text.text);
            text_area.set_display(Display::Block);
            text_area.set_border_width_all(px(0));
            text_area.set_disabled(true);
            text_area
        };

        text.set_ranged_styles(self.styled_text.style.clone());
        self.push(text.as_dyn_element());
        self.styled_text = StyledText::new();
    }

    pub fn push_link(&mut self, url: String) {
        self.link = Some((self.styled_text.text.len(), url));
    }

    pub fn pop_link(&mut self) {
        if let Some((link_start, link)) = &self.link {
            let end = self.styled_text.text.len();
            self.styled_text
                .style
                .styles
                .push((*link_start..end, TextStyleProperty::Link(link.clone())));
            self.styled_text
                .style
                .styles
                .push((*link_start..end, TextStyleProperty::Color(Brush::Color(rgb(0, 0, 238)))));
            self.link = None;
        }
    }

    pub fn push_bold(&mut self) {
        self.bold = Some(self.styled_text.text.len())
    }

    pub fn push_italic(&mut self) {
        self.italic = Some(self.styled_text.text.len());
    }

    pub fn pop_bold(&mut self) {
        if let Some(bold_start) = self.bold {
            let end = self.styled_text.text.len();
            self.styled_text
                .style
                .styles
                .push((bold_start..end, TextStyleProperty::FontWeight(FontWeight::BOLD)));
            self.bold = None;
        }
    }

    pub fn pop_italic(&mut self) {
        if let Some(start) = self.italic {
            let end = self.styled_text.text.len();
            self.styled_text
                .style
                .styles
                .push((start..end, TextStyleProperty::FontStyle(FontStyle::Italic)));
            self.italic = None;
        }
    }
}

pub fn render_markdown(markdown: &str) -> DynElement {
    let parser = pulldown_cmark::Parser::new(markdown);
    let mut renderer = MarkdownRenderer::new();

    for event in parser {
        match event {
            Event::Start(tag) => match tag {
                Tag::Paragraph => {}
                Tag::Heading { .. } => {
                    renderer.push_bold();
                    renderer.font_size = Some(renderer.styled_text.text.len());
                }
                Tag::BlockQuote(_) => {}
                Tag::CodeBlock(code_block_kind) => {
                    renderer.code_block_kind = Some(code_block_kind);
                }
                Tag::HtmlBlock => {}
                Tag::List(item) => {
                    renderer.push_rich_text(None);
                    let children_count = renderer.list_ids.len();
                    renderer.push_list_id(item);
                    let padding = if children_count == 0 { 0 } else { 20 };
                    let list = Container::new();
                    list.set_display(Display::Flex);
                    list.set_flex_direction(FlexDirection::Column);
                    list.set_margin(px(0), px(0), px(0), px(padding));
                    renderer.push_container(list.as_dyn_element());
                }
                Tag::Item => {
                    if let Some(id) = renderer.list_id() {
                        let offset = renderer.current_element().borrow().element_data().children.len() as u64;
                        renderer.push_text(&format!("{}. ", id + offset));
                    } else {
                        renderer.push_text("• ");
                    }
                    let item_container = Container::new();
                    item_container.set_display(Display::Block);
                    item_container.set_border_width_all(px(0));
                    renderer.push_container(item_container.as_dyn_element());
                }
                Tag::Emphasis => {
                    renderer.push_italic();
                }
                Tag::Strong => {
                    renderer.push_bold();
                }
                Tag::Strikethrough => {}
                Tag::Superscript => {}
                Tag::Subscript => {}
                Tag::Link { dest_url, .. } => {
                    renderer.push_link(dest_url.to_string());
                }
                Tag::Image { dest_url, .. } => {
                    let resource = if dest_url.starts_with("http") {
                        ResourceId::Url(dest_url.to_string())
                    } else {
                        ResourceId::File(PathBuf::from_str(&dest_url).expect("Invalid file path for image"))
                    };
                    let container = Container::new();
                    let image = Image::new(resource);
                    image.set_width(Unit::Auto);
                    image.set_height(Unit::Auto);
                    container.push_child(image);
                    renderer.push(container.as_dyn_element());
                }
                _ => {}
            },
            Event::End(tag) => {
                match tag {
                    TagEnd::Paragraph => {
                        renderer.push_rich_text(None);
                    }
                    TagEnd::Heading(level) => {
                        if let Some(font_size) = renderer.font_size {
                            let size = match level {
                                HeadingLevel::H1 => 32.0,
                                HeadingLevel::H2 => 24.0,
                                HeadingLevel::H3 => 20.0,
                                HeadingLevel::H4 => 18.0,
                                HeadingLevel::H5 => 16.0,
                                HeadingLevel::H6 => 14.0,
                            };
                            renderer.styled_text.style.styles.push((
                                font_size..renderer.styled_text.text.len(),
                                TextStyleProperty::FontSize(size),
                            ));
                        }
                        renderer.pop_bold();
                        // Chosen margin for headings
                        let margin = match level {
                            HeadingLevel::H1 => 40,
                            HeadingLevel::H2 => 30,
                            HeadingLevel::H3 => 25,
                            HeadingLevel::H4 => 20,
                            HeadingLevel::H5 => 15,
                            HeadingLevel::H6 => 10,
                        };
                        let text_area = TextArea::new("");
                        text_area.set_margin(px(margin), px(0), px(margin), px(0));
                        text_area.set_border_width_all(px(0));
                        text_area.set_disabled(true);
                        renderer.push_rich_text(Some(text_area));
                        renderer.font_size = None;
                    }
                    TagEnd::BlockQuote(_) => {}
                    TagEnd::CodeBlock =>
                    {
                        #[cfg(feature = "code_highlighting")]
                        if let Some(code_block_kind) = renderer.code_block_kind.take() {
                            let language = match code_block_kind {
                                pulldown_cmark::CodeBlockKind::Fenced(lang) => lang.to_string(),
                                pulldown_cmark::CodeBlockKind::Indented => "plaintext".to_string(),
                            };
                            let code_editor =
                                CodeEditor::new(&renderer.styled_text.text, &language, "base16-ocean.dark");
                            renderer.push(code_editor.as_dyn_element());
                            renderer.styled_text = StyledText::new();
                        }
                    }
                    TagEnd::HtmlBlock => {}
                    TagEnd::List(_ordered) => {
                        renderer.pop_list_id();
                        renderer.pop_container();
                    }
                    TagEnd::Item => {
                        renderer.push_rich_text(None);
                        renderer.pop_container();
                    }
                    TagEnd::Emphasis => {
                        renderer.pop_italic();
                    }
                    TagEnd::Strong => {
                        renderer.pop_bold();
                    }
                    TagEnd::Strikethrough => {}
                    TagEnd::Superscript => {}
                    TagEnd::Subscript => {}
                    TagEnd::Link => {
                        renderer.pop_link();
                    }
                    TagEnd::Image => {
                        let text = &renderer.styled_text.text;
                        let text = Text::new(text);
                        renderer.push(text.as_dyn_element());
                        renderer.styled_text = StyledText::new();
                    }
                    TagEnd::MetadataBlock(_) => {}
                    _ => {}
                }
            }
            Event::Text(text) => {
                renderer.styled_text.text.push_str(&text);
            }
            Event::Code(text) => {
                let range = renderer.styled_text.text.len()..renderer.styled_text.text.len() + text.len();
                let font_family = "monospace";
                renderer
                    .styled_text
                    .style
                    .styles
                    .push((range.clone(), TextStyleProperty::FontFamily(font_family.to_string())));
                renderer
                    .styled_text
                    .style
                    .styles
                    .push((range.clone(), TextStyleProperty::FontSize(14.0)));
                renderer
                    .styled_text
                    .style
                    .styles
                    .push((range.clone(), TextStyleProperty::FontWeight(FontWeight::NORMAL)));
                let byte_range = renderer.styled_text.text.len()..renderer.styled_text.text.len() + text.len();
                renderer.styled_text.style.styles.push((
                    byte_range,
                    TextStyleProperty::BackgroundBrush(Brush::Color(rgb(0x2e, 0x2e, 0x2e))),
                ));
                renderer
                    .styled_text
                    .style
                    .styles
                    .push((range.clone(), TextStyleProperty::Color(Brush::Color(Color::WHITE))));
                renderer.styled_text.text.push_str(&text);
            }
            Event::SoftBreak => {
                renderer.push_text(" ");
            }
            Event::HardBreak => {
                renderer.push_text("\n");
            }
            Event::Rule => {
                let rule = Container::new();
                rule.set_display(Display::Block);
                rule.set_width(pct(100));
                rule.set_height(px(1));
                rule.set_background_color(rgb(0xD3, 0xD3, 0xD3));
                rule.set_margin(px(20), px(0), px(20), px(0));
                renderer.push(rule.as_dyn_element());
            }
            _ => {}
        }
    }

    renderer.element_stack.remove(0)
}
