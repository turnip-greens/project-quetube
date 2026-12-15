use yew::prelude::*;

#[function_component(App)]
fn app() -> Html {
    html! {
        < Home />
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
