// src/form.rs
use yew::prelude::*;
use gloo_net::http::Request;
use web_sys::HtmlInputElement;
use wasm_bindgen_futures;

#[function_component(Form)]
pub fn form() -> Html {
    let email = use_state(|| String::new());
    let password = use_state(|| String::new());
    let full_name = use_state(|| String::new());
    let phone = use_state(|| String::new());
    let is_loading = use_state(|| false);

    let onsubmit = {
        let email = email.clone();
        let password = password.clone();
        let full_name = full_name.clone();
        let phone = phone.clone();
        let is_loading = is_loading.clone(); // Clone pour le scope principal

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            web_sys::console::log_1(&"✅ Formulaire soumis !".into());

            let email_val = (*email).clone();
            let password_val = (*password).clone();
            let full_name_val = (*full_name).clone();
            let phone_val = (*phone).clone();

            // Clone pour la future asynchrone
            let is_loading_async = is_loading.clone();
            is_loading.set(true);

            wasm_bindgen_futures::spawn_local(async move {
                // ✅ URL relative grâce au proxy Trunk
                let url = "/api/users";

                let body = serde_json::json!({
                    "email": email_val,
                    "password": password_val,
                    "full_name": full_name_val,
                    "phone": phone_val
                });

                match Request::post(url)
                    .header("Content-Type", "application/json")
                    .json(&body)
                    .expect("Échec sérialisation JSON")
                    .send()
                    .await
                {
                    Ok(response) => {
                        is_loading_async.set(false);
                        if response.status() == 201 || response.status() == 200 {
                            web_sys::console::log_1(&"🎉 Utilisateur créé !".into());
                        } else {
                            let text = response.text().await.unwrap_or_default();
                            web_sys::console::error_1(
                                &format!("Erreur API : {} - {}", response.status(), text).into()
                            );
                        }
                    }
                    Err(err) => {
                        is_loading_async.set(false);
                        web_sys::console::error_1(
                            &format!("❌ Erreur réseau : {:?}", err).into()
                        );
                    }
                }
            });
        })
    };

    // ... les callbacks d'input restent identiques ...
    let on_email_input = {
        let email = email.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            email.set(input.value());
        })
    };

    let on_password_input = {
        let password = password.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            password.set(input.value());
        })
    };

    let on_full_name_input = {
        let full_name = full_name.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            full_name.set(input.value());
        })
    };

    let on_phone_input = {
        let phone = phone.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            phone.set(input.value());
        })
    };

    html! {
        <form onsubmit={onsubmit} class="form-container">
            <h2>{"Créer un compte"}</h2>
            <div class="form-group">
                <label for="email">{"Email *"}</label>
                <input type="email" id="email" value={(*email).clone()} oninput={on_email_input} required=true />
            </div>
            <div class="form-group">
                <label for="password">{"Mot de passe *"}</label>
                <input type="password" id="password" value={(*password).clone()} oninput={on_password_input} required=true />
            </div>
            <div class="form-group">
                <label for="full_name">{"Nom complet *"}</label>
                <input type="text" id="full_name" value={(*full_name).clone()} oninput={on_full_name_input} required=true />
            </div>
            <div class="form-group">
                <label for="phone">{"Téléphone *"}</label>
                <input type="tel" id="phone" value={(*phone).clone()} oninput={on_phone_input} required=true />
            </div>
            <button type="submit" disabled={*is_loading}>
                {if *is_loading { "Envoi..." } else { "S'inscrire" }}
            </button>
        </form>
    }
}