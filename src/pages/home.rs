use yew::prelude::*;

#[function_component(Home)] 
pub fn home_page() -> Html {          
    
    html! {
        <main>
            <h1>{ "Welcome to Quetube" }</h1>
            <>
                <p>{"Haiii~ Welcome to "}<strong>{"QueTube"}</strong>{"!!! Want to watch anime without those pesky ads or service fee's."}</p>
            </>
        </main>
    }
}