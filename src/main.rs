use yew::prelude::*;
use web_sys::HtmlInputElement;

#[function_component(App)]
fn app() -> Html {
    // Состояния для всех четырёх полей
    let deposit = use_state(|| 3600.0_f64);
    let risk_pct = use_state(|| 3.0_f64);
    let sl_pct = use_state(|| 1.0_f64);
    let leverage = use_state(|| 10.0_f64);

    // Расчёты (точно как в Excel)
    let risk_usd = *deposit * (*risk_pct / 100.0);
    let position = if *sl_pct > 0.0 { risk_usd / (*sl_pct / 100.0) } else { 0.0 };
    let margin = if *leverage > 0.0 { position / *leverage } else { 0.0 };
    let free_after = *deposit - margin;

    // Хелпер для создания oninput-колбэка
    macro_rules! on_input {
        ($state:expr) => {{
            let state = $state.clone();
            Callback::from(move |e: InputEvent| {
                let input: HtmlInputElement = e.target_unchecked_into();
                state.set(input.value().parse().unwrap_or(0.0));
            })
        }};
    }

    let on_deposit = on_input!(deposit);
    let on_risk = on_input!(risk_pct);
    let on_sl = on_input!(sl_pct);
    let on_lev = on_input!(leverage);

    html! {
        <div style="background:#0f172a;color:#e2e8f0;min-height:100vh;padding:20px;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;box-sizing:border-box;">
            <div style="max-width:480px;margin:0 auto;">
                <h1 style="font-size:22px;margin:0 0 4px 0;">{"Калькулятор риска"}</h1>
                <p style="color:#64748b;font-size:13px;margin:0 0 20px 0;">{"Управление капиталом и рисками"}</p>

                // Поле: Депозит
                <div style="margin-bottom:14px;">
                    <label style="display:block;font-size:13px;color:#94a3b8;margin-bottom:6px;">{"Общий депозит, $"}</label>
                    <input
                        type="number"
                        value={deposit.to_string()}
                        oninput={on_deposit}
                        style="width:100%;padding:12px;border-radius:10px;border:1px solid #334155;background:#1e293b;color:#e2e8f0;font-size:16px;box-sizing:border-box;"
                    />
                </div>

                // Поле: Риск %
                <div style="margin-bottom:14px;">
                    <label style="display:block;font-size:13px;color:#94a3b8;margin-bottom:6px;">{"Риск на сделку, %"}</label>
                    <input
                        type="number"
                        step="0.1"
                        value={risk_pct.to_string()}
                        oninput={on_risk}
                        style="width:100%;padding:12px;border-radius:10px;border:1px solid #334155;background:#1e293b;color:#e2e8f0;font-size:16px;box-sizing:border-box;"
                    />
                </div>

                // Поле: Стоп-лосс %
                <div style="margin-bottom:14px;">
                    <label style="display:block;font-size:13px;color:#94a3b8;margin-bottom:6px;">{"Стоп-лосс, % (движение цены)"}</label>
                    <input
                        type="number"
                        step="0.1"
                        value={sl_pct.to_string()}
                        oninput={on_sl}
                        style="width:100%;padding:12px;border-radius:10px;border:1px solid #334155;background:#1e293b;color:#e2e8f0;font-size:16px;box-sizing:border-box;"
                    />
                </div>

                // Поле: Плечо
                <div style="margin-bottom:20px;">
                    <label style="display:block;font-size:13px;color:#94a3b8;margin-bottom:6px;">{"Кредитное плечо, x"}</label>
                    <input
                        type="number"
                        step="1"
                        value={leverage.to_string()}
                        oninput={on_lev}
                        style="width:100%;padding:12px;border-radius:10px;border:1px solid #334155;background:#1e293b;color:#e2e8f0;font-size:16px;box-sizing:border-box;"
                    />
                </div>

                // Результаты
                <div style="background:#1e293b;border:1px solid #334155;border-radius:14px;padding:16px;">
                    <ResultRow label="Потеря в $ на сделку" value={format!("${:.2}", risk_usd)} color="#f87171" />
                    <ResultRow label="Общий объём позиции" value={format!("${:.2}", position)} color="#38bdf8" />
                    <ResultRow label="Маржа на фьючерсах" value={format!("${:.2}", margin)} color="#facc15" />
                    <ResultRow label="Свободно после входа" value={format!("${:.2}", free_after)} color="#4ade80" last={true} />
                </div>
            </div>
        </div>
    }
}

// Вспомогательный компонент для строки результата
#[derive(Properties, PartialEq)]
struct ResultRowProps {
    label: String,
    value: String,
    color: String,
    #[prop_or(false)]
    last: bool,
}

#[function_component(ResultRow)]
fn result_row(props: &ResultRowProps) -> Html {
    let border = if props.last { "none" } else { "1px solid #334155" };
    html! {
        <div style={format!("display:flex;justify-content:space-between;padding:10px 0;border-bottom:{};", border)}>
            <span style="color:#94a3b8;font-size:14px;">{ &props.label }</span>
            <span style={format!("color:{};font-size:15px;font-weight:600;", props.color)}>{ &props.value }</span>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}