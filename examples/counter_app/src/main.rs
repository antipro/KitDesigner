use gpui_kit::{
    App, AppContext as _, Bounds, TitlebarOptions, Window, WindowBounds, WindowOptions,
    application, init, open_window, px, size,
};
use gxml_render::{GxmlController, GxmlEventContext, GxmlEventPayload, GxmlView};

const COUNTER_GXML: &str = include_str!("../ui/counter.gxml");

struct CounterController {
    count: i32,
    step: i32,
    note: String,
}

impl Default for CounterController {
    fn default() -> Self {
        Self {
            count: 0,
            step: 1,
            note: String::new(),
        }
    }
}

impl CounterController {
    fn sync_ui(&self, event: &mut GxmlEventContext<'_>) {
        event.set_attr("count_label", "label", self.count.to_string());
        let pct = (self.count.clamp(0, 10) * 10).to_string();
        event.set_attr("goal_progress", "value", pct);
        let status = if self.note.is_empty() {
            format!("Step: {}", self.step)
        } else {
            format!("Step: {} · {}", self.step, self.note)
        };
        event.set_attr("status_label", "label", status);
    }
}

impl GxmlController for CounterController {
    fn on_event(&mut self, event: &mut GxmlEventContext<'_>, _window: &mut Window, _cx: &mut App) {
        match event.event_name.as_str() {
            "increment" => self.count += self.step,
            "decrement" => self.count -= self.step,
            "reset" => self.count = 0,
            "toggle_step" => {
                if let GxmlEventPayload::Bool(enabled) = event.payload {
                    self.step = if enabled { 2 } else { 1 };
                }
            }
            "note_changed" => {
                if let GxmlEventPayload::Text(text) = &event.payload {
                    self.note = text.clone();
                }
            }
            _ => return,
        }
        self.sync_ui(event);
    }
}

fn build_counter_view() -> GxmlView {
    GxmlView::from_str(COUNTER_GXML)
        .expect("counter.gxml should be valid GXML")
        .with_controller(CounterController::default())
}

fn main() {
    application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            init(cx);
            let bounds = Bounds::centered(None, size(px(520.), px(420.)), cx);
            let _ = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("GXML Counter Example".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| build_counter_view()),
            );
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::TestAppContext;

    #[gpui_kit::test]
    fn counter_example_renders_and_handles_gxml_events(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (handle, view) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                        None,
                        size(px(520.), px(420.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| build_counter_view()),
            )
            .expect("open example window")
        });

        let button_elem_id = |doc: &gxml_render::GxmlDocument, target_id: &str| {
            fn walk(node: &gxml_render::GxmlNode, path: &str, id: &str) -> Option<gpui_kit::ElementId> {
                if node.id() == Some(id) {
                    return Some(gpui_kit::ElementId::Name(
                        format!("gxml-{}-{}", path, node.uid).into(),
                    ));
                }
                for (i, c) in node.children.iter().enumerate() {
                    if let Some(found) = walk(c, &format!("{path}.{i}"), id) {
                        return Some(found);
                    }
                }
                None
            }
            walk(&doc.root, "0", target_id).expect("node id exists")
        };

        let (inc_id, dec_id, reset_id) = cx.read(|cx| {
            let doc = &view.read(cx).runtime.document;
            (
                button_elem_id(doc, "inc_btn"),
                button_elem_id(doc, "dec_btn"),
                button_elem_id(doc, "reset_btn"),
            )
        });

        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click(inc_id.clone(), cx);
            window.render_frame(cx);
            window.click(inc_id, cx);
            window.render_frame(cx);
        })
        .unwrap();

        cx.read(|cx| {
            let doc = &view.read(cx).runtime.document;
            assert_eq!(doc.find_by_id("count_label").and_then(|n| n.attr("label")), Some("2"));
            assert_eq!(doc.find_by_id("goal_progress").and_then(|n| n.attr("value")), Some("20"));
        });

        cx.update_window(handle, |_, window, cx| {
            window.click(dec_id, cx);
            window.render_frame(cx);
            window.click(reset_id, cx);
            window.render_frame(cx);
        })
        .unwrap();

        cx.read(|cx| {
            let doc = &view.read(cx).runtime.document;
            assert_eq!(doc.find_by_id("count_label").and_then(|n| n.attr("label")), Some("0"));
        });
    }
}
