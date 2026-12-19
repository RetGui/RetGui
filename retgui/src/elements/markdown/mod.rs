use std::path::PathBuf;

use issho::Role;
use pulldown_cmark::{Event, HeadingLevel, Tag, TagEnd};

use retgui_primitives::brush::Brush;

use retgui_resource_manager::ResourceId;

use crate::elements::text::heading_font;
use crate::elements::{AsElement, CodeEditor, Container, DynElement, Element, Image, TextArea};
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
    heading: Option<HeadingLevel>,
    heading_has_image: bool,
    italic: Option<usize>,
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
            heading: None,
            heading_has_image: false,
            italic: None,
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

    pub fn push_rich_text(&mut self) {
        if self.styled_text.text.is_empty() {
            return;
        }

        let StyledText { text, mut style } = std::mem::replace(&mut self.styled_text, StyledText::new());
        let area = TextArea::new(&text);
        area.set_display(Display::Block);
        area.set_border_width_all(px(0));
        area.set_disabled(true);
        if let Some(level) = self.heading {
            let (size, weight) = heading_font(level as u8);
            style.styles.push((0..text.len(), TextStyleProperty::FontSize(size)));
            style
                .styles
                .push((0..text.len(), TextStyleProperty::FontWeight(weight)));
        }
        // TextArea provides the layout and selection for this static text.
        area.with_mut(|element| {
            let data = element.element_data_mut();
            data.set_accessibility_role(Role::Label);
            data.set_accessibility_enabled(true);
            data.set_accessibility_value("");
            data.set_accessibility_text_content(text.as_str());
        });
        if let Some(level) = self.heading
            && !self.heading_has_image
        {
            set_heading(&area, level);
        }
        area.set_ranged_styles(style);
        self.push(area.as_dyn_element());
    }

    fn push_image(&mut self, destination: &str, alt: &str) {
        // Retain one heading across all of its text and image blocks.
        if let Some(level) = self.heading
            && !self.heading_has_image
        {
            let heading = Container::new();
            heading.set_display(Display::Block);
            set_heading(&heading, level);
            self.push_container(heading.as_dyn_element());
            self.heading_has_image = true;
        }
        // Images are rendered as separate blocks. Flush the surrounding
        // inline text in order and restart any styles crossing the image.
        let bold = self.bold.is_some();
        let italic = self.italic.is_some();
        self.pop_bold();
        self.pop_italic();
        self.push_rich_text();
        if bold {
            self.push_bold();
        }
        if italic {
            self.push_italic();
        }
        let resource = if destination.starts_with("http") {
            ResourceId::Url(destination.to_owned())
        } else {
            ResourceId::File(PathBuf::from(destination))
        };
        let image = Image::new(resource);
        image.set_width(Unit::Auto);
        image.set_height(Unit::Auto);
        image.set_accessibility_label(alt);
        if alt.trim().is_empty() {
            image.set_decorative(true);
        }
        let container = Container::new();
        container.push_child(image);
        self.push(container.as_dyn_element());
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

fn set_heading(element: &impl Element, level: HeadingLevel) {
    let margin = [40, 30, 25, 20, 15, 10][level as usize - 1];
    element.set_margin(px(margin), px(0), px(margin), px(0));
    element.with_mut(|element| {
        let data = element.element_data_mut();
        data.set_accessibility_role(Role::Heading);
        if let Some(key) = data.access_key
            && let Some(mut node) = data.access_tree.get_node_mut(key)
        {
            node.set_heading_level(level as u8);
        }
    });
}

// The events between image tags describe its alternative text, not a caption.
fn image_alt<'a>(events: &mut impl Iterator<Item = Event<'a>>) -> String {
    let mut alt = String::new();
    let mut depth = 1;
    for event in events {
        match event {
            Event::Text(text) | Event::Code(text) => alt.push_str(&text),
            Event::SoftBreak | Event::HardBreak => alt.push(' '),
            Event::Start(Tag::Image { .. }) => depth += 1,
            Event::End(TagEnd::Image) => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    alt
}

pub fn render_markdown(markdown: &str) -> DynElement {
    let mut parser = pulldown_cmark::Parser::new(markdown);
    let mut renderer = MarkdownRenderer::new();

    while let Some(event) = parser.next() {
        match event {
            Event::Start(tag) => match tag {
                Tag::Paragraph => {}
                Tag::Heading { level, .. } => {
                    renderer.heading = Some(level);
                }
                Tag::BlockQuote(_) => {}
                Tag::CodeBlock(code_block_kind) => {
                    renderer.code_block_kind = Some(code_block_kind);
                }
                Tag::HtmlBlock => {}
                Tag::List(item) => {
                    renderer.push_rich_text();
                    let children_count = renderer.list_ids.len();
                    renderer.push_list_id(item);
                    let padding = if children_count == 0 { 0 } else { 20 };
                    let list = Container::new();
                    list.set_accessibility_role(Role::List);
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
                    item_container.set_accessibility_role(Role::ListItem);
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
                Tag::Image { dest_url, .. } => {
                    renderer.push_image(&dest_url, &image_alt(&mut parser));
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Paragraph => {
                    renderer.push_rich_text();
                }
                TagEnd::Heading(_) => {
                    renderer.push_rich_text();
                    if renderer.heading_has_image {
                        renderer.pop_container();
                        renderer.heading_has_image = false;
                    }
                    renderer.heading = None;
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
                        let code_editor = CodeEditor::new(&renderer.styled_text.text, &language, "base16-ocean.dark");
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
                    renderer.push_rich_text();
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
                TagEnd::MetadataBlock(_) => {}
                _ => {}
            },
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
                rule.set_accessibility_role(Role::Separator);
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
