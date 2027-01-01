use serde_json::{Value, json};

use super::action_cases::CANVAS_CENTER_CLICK_JS;

pub struct ActionSpec {
    pub name: &'static str,
    pub action: Value,
    pub effect: &'static str,
}

fn spec(name: &'static str, action: Value, effect: &'static str) -> ActionSpec {
    ActionSpec {
        name,
        action,
        effect,
    }
}

pub fn action_specs((pad_x, pad_y): (i64, i64), drag: Value) -> Vec<ActionSpec> {
    let click_counter = json!({"action": "click", "selector": "#counter-btn"});
    vec![
        spec(
            "click",
            click_counter.clone(),
            "document.getElementById('count').textContent==='1'",
        ),
        spec(
            "dblclick",
            json!({"action": "dblclick", "selector": "#counter-btn"}),
            "window.dblCount===1",
        ),
        spec(
            "click_xy",
            json!({"action": "click_xy", "x": pad_x, "y": pad_y}),
            CANVAS_CENTER_CLICK_JS,
        ),
        spec(
            "hover",
            json!({"action": "hover", "selector": "#menu"}),
            "document.getElementById('menu').classList.contains('open')",
        ),
        spec(
            "drag",
            drag,
            "window.dragLog.down==='box-a'&&window.dragLog.up==='box-b'",
        ),
        spec(
            "type",
            json!({"action": "type", "selector": "#text-input", "text": "hello"}),
            "document.getElementById('text-input').value==='hello'",
        ),
        spec(
            "scroll",
            json!({"action": "scroll", "dy": 700}),
            "Math.round(window.scrollY)===700",
        ),
        spec(
            "press",
            json!({"action": "press", "selector": "#key-input", "key": "Enter"}),
            "window.keyLog.indexOf('Enter')>=0",
        ),
        spec(
            "shortcut",
            json!({"action": "shortcut", "selector": "#key-input", "keys": "ctrl+a"}),
            "window.keyLog.indexOf('ctrl+a')>=0",
        ),
        spec(
            "select",
            json!({"action": "select", "selector": "#color", "text": "blue"}),
            "document.getElementById('color').value==='blue'",
        ),
        spec(
            "check",
            json!({"action": "check", "selector": "#agree"}),
            "document.getElementById('agree').checked===true",
        ),
        spec(
            "fill_form",
            json!({"action":"fill_form","fields":[{"selector":"#text-input","value":"Mochi"},{"selector":"#key-input","value":"Ready"}]}),
            "document.getElementById('text-input').value==='Mochi' && document.getElementById('key-input').value==='Ready'",
        ),
        spec(
            "draw",
            json!({"action":"draw","selector":"#pad","points":[{"x":10,"y":12},{"x":30,"y":35},{"x":50,"y":55}]}),
            "window.drawEvents.join(',')==='pointerdown,pointermove,pointerup'",
        ),
        spec(
            "batch",
            json!({"action": "batch", "delay_ms": 80, "steps": [click_counter, click_counter, click_counter]}),
            "document.getElementById('count').textContent==='3'",
        ),
        spec(
            "eval_js",
            json!({"action": "eval_js", "code": "return 1+1"}),
            "true",
        ),
    ]
}
