use yew::Renderer;
use yew::prelude::*;


pub mod  form;
use  form::Form;

fn  main() {
    Renderer::<Form>::new().render();
}