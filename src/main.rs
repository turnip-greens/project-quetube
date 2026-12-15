use yew::prelude::*;

mod pages;
use pages::home::Home;

#[function_component(App)]
fn app() -> Html {
    html! {
        < Home />
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
