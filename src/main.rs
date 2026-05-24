use gpui::*;
use gpui_component::{
    Root,
    select::{SearchableVec, Select, SelectState},
    v_flex,
};

pub struct HelloWorld;

impl Render for HelloWorld {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let languages: SearchableVec<String> = SearchableVec::new(vec![
            "Rust".into(),
            "TypeScript".into(),
            "Go".into(),
            "Python".into(),
            "JavaScript".into(),
        ]);

        let state = cx.new(|cx| SelectState::new(languages, None, window, cx));

        v_flex()
            .p_5()
            .gap_2()
            .size_full()
            .items_center()
            .justify_center()
            .child(
                Select::new(&state)
                    .placeholder("Select event...")
                    .title_prefix("Language: "),
            )
    }
}

fn main() {
    let app = gpui_platform::application().with_assets(gpui_component_assets::Assets);

    app.run(move |cx| {
        // This must be called before using any GPUI Component features.
        gpui_component::init(cx);

        cx.spawn(async move |cx| {
            cx.open_window(WindowOptions::default(), |window, cx| {
                let view = cx.new(|_| HelloWorld);
                // This first level on the window, should be a Root.
                cx.new(|cx| Root::new(view, window, cx))
            })
            .expect("Failed to open window");
        })
        .detach();
    });
}
