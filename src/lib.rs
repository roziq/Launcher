//! Logika Social Hub dalam Rust (WebAssembly).
use js_sys::{Array, Date, Object, Reflect, JSON};
use std::cell::{Cell, RefCell};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::*;

const STORE: &str = "socialHubV3";
const ORDER: &str = "socialHubV3Order";

thread_local! {
    static EDITING: Cell<bool> = Cell::new(false);
    static FILTER: RefCell<String> = RefCell::new("Semua".into());
    static DEFAULTS: RefCell<Vec<Item>> = RefCell::new(Vec::new());
    static TOAST: Cell<i32> = Cell::new(0);
}

#[derive(Clone)]
struct Item { name: String, url: String, category: String, icon: String, sub: String, custom: bool }

impl Item {
    fn key(&self) -> String {
        format!("{}:{}:{}", if self.custom { "c" } else { "d" }, self.name.to_lowercase(), self.url)
    }
}

fn win() -> Window { window().unwrap() }
fn doc() -> Document { win().document().unwrap() }
fn el<T: JsCast>(id: &str) -> T { doc().get_element_by_id(id).unwrap().unchecked_into() }
fn storage() -> Option<Storage> { win().local_storage().ok().flatten() }
fn prop(o: &JsValue, k: &str) -> String {
    Reflect::get(o, &k.into()).ok().and_then(|v| v.as_string()).unwrap_or_default()
}
fn set(o: &JsValue, k: &str, v: impl Into<JsValue>) { let _ = Reflect::set(o, &k.into(), &v.into()); }
fn data(e: &Element, k: &str) -> String { e.get_attribute(&format!("data-{k}")).unwrap_or_default() }

/// Daftarkan event listener yang hidup selama elemennya ada.
fn on(t: &EventTarget, name: &str, f: impl FnMut(Event) + 'static) {
    let c = Closure::<dyn FnMut(Event)>::new(f);
    let _ = t.add_event_listener_with_callback(name, c.as_ref().unchecked_ref());
    c.forget();
}

/// Hanya menerima URL http/https.
fn safe_url(v: &str) -> Option<String> {
    let u = Url::new(v).ok()?;
    matches!(u.protocol().as_str(), "http:" | "https:").then(|| u.href())
}

fn cards() -> Vec<HtmlElement> {
    let c = el::<Element>("apps").children();
    (0..c.length()).filter_map(|i| c.item(i)).map(|e| e.unchecked_into()).collect()
}

fn toast(msg: &str) {
    let t: Element = el("toast");
    t.set_text_content(Some(msg));
    let _ = t.class_list().add_1("show");
    win().clear_timeout_with_handle(TOAST.get());
    let hide = Closure::once_into_js(move || { let _ = t.class_list().remove_1("show"); });
    if let Ok(h) = win().set_timeout_with_callback_and_timeout_and_arguments_0(hide.unchecked_ref(), 2600) {
        TOAST.set(h);
    }
}

fn clock() {
    let d = Date::new_0();
    let t = Object::new();
    set(&t, "hour12", false);
    el::<Element>("time").set_text_content(Some(&String::from(d.to_locale_time_string_with_options("id-ID", &t))));
    let o = Object::new();
    for (k, v) in [("weekday", "long"), ("day", "numeric"), ("month", "long"), ("year", "numeric")] { set(&o, k, v); }
    el::<Element>("date").set_text_content(Some(&String::from(d.to_locale_date_string("id-ID", &o))));
}

/// Validasi array pintasan dari penyimpanan atau file backup (maks. 100).
fn parse_items(v: &JsValue) -> Vec<Item> {
    if !Array::is_array(v) { return Vec::new(); }
    Array::from(v).iter().filter_map(|o| {
        let name = prop(&o, "name");
        let category = prop(&o, "category");
        let url = safe_url(&prop(&o, "url"))?;
        (!name.trim().is_empty()).then(|| Item { name, url, category, icon: prop(&o, "icon"), sub: prop(&o, "sub"), custom: true })
    }).take(100).collect()
}

fn read_json(key: &str) -> JsValue {
    storage().and_then(|s| s.get_item(key).ok().flatten())
        .and_then(|s| JSON::parse(&s).ok()).unwrap_or(JsValue::NULL)
}

fn custom_array() -> Array {
    cards().iter().filter(|a| data(a, "custom") == "1").map(|a| {
        let o = Object::new();
        for k in ["name", "category", "icon", "sub"] { set(&o, k, data(a, k)); }
        set(&o, "url", a.get_attribute("href").unwrap_or_default());
        set(&o, "custom", true);
        JsValue::from(o)
    }).collect()
}

fn order_array() -> Array { cards().iter().map(|a| JsValue::from(data(a, "key"))).collect() }

fn save(key: &str, v: &JsValue) -> bool {
    let Ok(s) = JSON::stringify(v) else { return false };
    storage().is_some_and(|st| st.set_item(key, &String::from(s)).is_ok())
}

fn persist() {
    let a = save(STORE, &custom_array());
    let b = save(ORDER, &order_array());
    if !(a && b) { toast("Penyimpanan penuh. Ekspor backup atau hapus data lama."); }
}

fn filter_cards() {
    let q = el::<HtmlInputElement>("search").value().trim().to_lowercase();
    let filter = FILTER.with_borrow(|f| f.clone());
    let mut n = 0;
    for a in cards() {
        let hay = format!("{} {} {}", data(&a, "name"), data(&a, "sub"), data(&a, "category")).to_lowercase();
        let ok = (filter == "Semua" || data(&a, "category") == filter) && hay.contains(&q);
        a.set_hidden(!ok);
        if ok { n += 1; }
    }
    el::<Element>("count").set_text_content(Some(&format!("{n} aplikasi")));
    let _ = el::<HtmlElement>("empty").style().set_property("display", if n > 0 { "none" } else { "block" });
}

fn div(class: &str, text: &str) -> Element {
    let d = doc().create_element("div").unwrap();
    d.set_class_name(class);
    d.set_text_content(Some(text));
    d
}

fn card(item: &Item) -> HtmlElement {
    let a: HtmlElement = doc().create_element("a").unwrap().unchecked_into();
    a.set_class_name("app");
    let icon = if item.icon.is_empty() { item.name.chars().take(1).collect::<String>().to_uppercase() } else { item.icon.clone() };
    let or = |s: &str, d: &str| if s.is_empty() { d.to_string() } else { s.to_string() };
    let (cat, sub) = (or(&item.category, "Lainnya"), or(&item.sub, "Pintasan favorit"));
    for (k, v) in [("href", item.url.as_str()), ("target", "_blank"), ("rel", "noopener noreferrer"),
        ("data-name", &item.name), ("data-category", &cat), ("data-icon", &icon), ("data-sub", &sub),
        ("data-custom", if item.custom { "1" } else { "0" }), ("data-key", &item.key())] {
        let _ = a.set_attribute(k, v);
    }
    let text = div("apptext", "");
    let _ = text.append_child(&div("appname", &item.name));
    let _ = text.append_child(&div("appsub", &sub));
    let _ = a.append_child(&div("appicon", &icon));
    let _ = a.append_child(&text);
    if item.custom {
        let actions = div("appactions", "");
        let del = doc().create_element("button").unwrap();
        del.set_class_name("mini");
        del.set_text_content(Some("×"));
        let _ = del.set_attribute("type", "button");
        let _ = del.set_attribute("aria-label", &format!("Hapus {}", item.name));
        let card = a.clone();
        on(&del, "click", move |e| { e.prevent_default(); e.stop_propagation(); card.remove(); persist(); filter_cards(); });
        let _ = actions.append_child(&del);
        let _ = a.append_child(&actions);
    }
    a.set_draggable(EDITING.get());

    let c = a.clone();
    on(&a, "dragstart", move |e| {
        if !EDITING.get() { e.prevent_default(); return; }
        let _ = c.class_list().add_1("dragging");
        if let Some(t) = e.unchecked_into::<DragEvent>().data_transfer() { let _ = t.set_data("text/plain", &data(&c, "key")); }
    });
    let c = a.clone();
    on(&a, "dragend", move |_| {
        let _ = c.class_list().remove_1("dragging");
        for x in cards() { let _ = x.class_list().remove_1("dragover"); }
        persist();
    });
    let c = a.clone();
    on(&a, "dragover", move |e| { if EDITING.get() { e.prevent_default(); let _ = c.class_list().add_1("dragover"); } });
    let c = a.clone();
    on(&a, "dragleave", move |_| { let _ = c.class_list().remove_1("dragover"); });
    let c = a.clone();
    on(&a, "drop", move |e| {
        if !EDITING.get() { return; }
        e.prevent_default();
        let _ = c.class_list().remove_1("dragover");
        let e: DragEvent = e.unchecked_into();
        let Some(key) = e.data_transfer().and_then(|t| t.get_data("text/plain").ok()) else { return };
        let Some(dragged) = cards().into_iter().find(|x| data(x, "key") == key) else { return };
        if key == data(&c, "key") { return; }
        let r = c.get_bounding_client_rect();
        let next = if (e.client_y() as f64) < r.top() + r.height() / 2.0 { Some(c.clone().unchecked_into::<Node>()) } else { c.next_sibling() };
        let _ = el::<Node>("apps").insert_before(&dragged, next.as_ref());
        persist();
    });
    a
}

fn render() {
    let grid: Element = el("apps");
    let mut items = DEFAULTS.with_borrow(|d| d.clone());
    items.extend(parse_items(&read_json(STORE)));
    let order = read_json(ORDER);
    if Array::is_array(&order) {
        let keys: Vec<String> = Array::from(&order).iter().filter_map(|k| k.as_string()).collect();
        // Pintasan yang tidak ada di daftar urutan ditaruh di akhir.
        items.sort_by_key(|i| keys.iter().position(|k| *k == i.key()).unwrap_or(usize::MAX));
    }
    grid.set_inner_html("");
    for i in &items { let _ = grid.append_child(&card(i)); }
    let _ = grid.class_list().toggle_with_force("editing", EDITING.get());
    filter_cards();
}

fn add_shortcut() {
    let name = el::<HtmlInputElement>("appName").value().trim().to_string();
    let url = safe_url(el::<HtmlInputElement>("appUrl").value().trim());
    let (false, Some(url)) = (name.is_empty(), url) else { return toast("Nama dan URL HTTP/HTTPS yang valid diperlukan.") };
    if cards().iter().any(|a| data(a, "name").to_lowercase() == name.to_lowercase()) { return toast("Nama aplikasi sudah ada."); }
    let item = Item { name, url, category: el::<HtmlSelectElement>("appCategory").value(),
        icon: el::<HtmlInputElement>("appIcon").value().trim().to_string(), sub: String::new(), custom: true };
    let _ = el::<Element>("apps").append_child(&card(&item));
    persist();
    el::<HtmlFormElement>("addForm").reset();
    let _ = el::<Element>("addForm").class_list().remove_1("show");
    filter_cards();
    toast("Pintasan ditambahkan.");
}

fn export() -> Result<(), JsValue> {
    let p = Object::new();
    set(&p, "app", "Social Hub");
    set(&p, "version", 3);
    set(&p, "exportedAt", String::from(Date::new_0().to_iso_string()));
    set(&p, "custom", custom_array());
    set(&p, "order", order_array());
    let json = JSON::stringify_with_replacer_and_space(&p, &JsValue::NULL, &2.into())?;
    let opt = BlobPropertyBag::new();
    opt.set_type("application/json");
    let blob = Blob::new_with_str_sequence_and_options(&Array::of1(&json), &opt)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let a: HtmlAnchorElement = doc().create_element("a")?.unchecked_into();
    a.set_href(&url);
    a.set_download("social-hub-backup.json");
    a.click();
    Url::revoke_object_url(&url)?;
    toast("Backup berhasil dibuat.");
    Ok(())
}

async fn import(file: File) {
    let parsed = wasm_bindgen_futures::JsFuture::from(file.text()).await.ok()
        .and_then(|t| t.as_string()).and_then(|t| JSON::parse(&t).ok());
    let Some(x) = parsed else { return toast("File backup tidak valid.") };
    let custom = Reflect::get(&x, &"custom".into()).unwrap_or(JsValue::NULL);
    if prop(&x, "app") != "Social Hub" || !Array::is_array(&custom) { return toast("Format backup tidak dikenali."); }
    let valid: Array = parse_items(&custom).iter().map(|i| {
        let o = Object::new();
        for (k, v) in [("name", &i.name), ("url", &i.url), ("category", &i.category), ("icon", &i.icon), ("sub", &i.sub)] { set(&o, k, v.as_str()); }
        set(&o, "custom", true);
        JsValue::from(o)
    }).collect();
    let ask = format!("Pulihkan {} pintasan dari backup? Pintasan tambahan saat ini akan diganti.", valid.length());
    if !win().confirm_with_message(&ask).unwrap_or(false) { return; }
    if !save(STORE, &valid) { return toast("Gagal menyimpan."); }
    let order = Reflect::get(&x, &"order".into()).unwrap_or(JsValue::NULL);
    if Array::is_array(&order) { save(ORDER, &order); }
    render();
    toast("Backup berhasil dipulihkan.");
}

#[wasm_bindgen(start)]
pub fn start() {
    // Pintasan bawaan dibaca dari HTML.
    DEFAULTS.set(cards().iter().filter_map(|a| Some(Item {
        name: data(a, "name"), url: safe_url(&a.get_attribute("href")?)?, category: data(a, "category"),
        icon: data(a, "icon"), sub: data(a, "sub"), custom: false,
    })).collect());
    clock();
    let tick = Closure::<dyn FnMut()>::new(clock);
    let _ = win().set_interval_with_callback_and_timeout_and_arguments_0(tick.as_ref().unchecked_ref(), 1000);
    tick.forget();
    render();

    on(&el::<EventTarget>("search"), "input", |_| filter_cards());
    on(&el::<EventTarget>("filters"), "click", |e| {
        let Some(b) = e.target().and_then(|t| t.unchecked_into::<Element>().closest("[data-filter]").ok().flatten()) else { return };
        FILTER.set(data(&b, "filter"));
        let all = el::<Element>("filters").children();
        for x in (0..all.length()).filter_map(|i| all.item(i)) { let _ = x.class_list().toggle_with_force("active", x == b); }
        filter_cards();
    });
    for id in ["toggleForm", "addTop"] {
        on(&el::<EventTarget>(id), "click", |_| {
            if el::<Element>("addForm").class_list().toggle("show").unwrap_or(false) { let _ = el::<HtmlElement>("appName").focus(); }
        });
    }
    on(&el::<EventTarget>("editMode"), "click", |_| {
        let now = !EDITING.get();
        EDITING.set(now);
        render();
        el::<Element>("editMode").set_text_content(Some(if now { "Selesai mengatur" } else { "Atur urutan / hapus" }));
        toast(if now { "Mode pengaturan aktif. Seret kartu untuk mengubah urutan." } else { "Urutan disimpan." });
    });
    on(&el::<EventTarget>("addForm"), "submit", |e| { e.prevent_default(); add_shortcut(); });
    on(&el::<EventTarget>("exportBtn"), "click", |_| { if export().is_err() { toast("Ekspor gagal."); } });
    on(&el::<EventTarget>("importBtn"), "click", |_| el::<HtmlElement>("importFile").click());
    on(&el::<EventTarget>("importFile"), "change", |_| {
        let input: HtmlInputElement = el("importFile");
        if let Some(f) = input.files().and_then(|f| f.get(0)) { wasm_bindgen_futures::spawn_local(import(f)); }
        input.set_value("");
    });
}
