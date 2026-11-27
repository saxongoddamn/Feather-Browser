use tao::{event::{Event, WindowEvent, ElementState}, event_loop::{ControlFlow, EventLoopBuilder}, window::WindowBuilder, keyboard::KeyCode};
use wry::{WebViewBuilder, WebView};
use url::Url;
#[derive(Debug)] enum Action { Go(String), Home, New, Switch(usize), Close }
fn address(s: &str) -> String {
 let s=s.trim();
 if let Ok(u)=Url::parse(s) { if matches!(u.scheme(),"http"|"https") { return u.into(); } }
 if !s.contains(char::is_whitespace) && s.contains('.') { if let Ok(u)=Url::parse(&format!("https://{s}")) { return u.into(); } }
 let mut u=Url::parse("https://duckduckgo.com/").unwrap(); u.query_pairs_mut().append_pair("q",s); u.into()
}
fn esc(s:&str)->String {s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;")}
fn home(tabs:&[String], current:usize)->String {
 let items=tabs.iter().enumerate().map(|(i,u)|format!("<button onclick=\"send('switch:{i}')\">{} {}</button>",if i==current {"●"}else{"○"},esc(u))).collect::<Vec<_>>().join("");
 format!(r#"<!doctype html><html><meta charset="utf-8"><meta name="viewport" content="width=device-width"><style>*{{box-sizing:border-box}}body{{background:#10151d;color:#e5edf5;font:16px Segoe UI,sans-serif;max-width:720px;margin:10vh auto;padding:24px}}h1{{font-size:48px;color:#73dbc4}}input,button{{font:inherit;padding:13px;border:1px solid #344454;border-radius:9px;background:#1d2935;color:#fff;margin:4px}}input{{width:100%;margin:8px 0}}button{{cursor:pointer;max-width:100%;overflow:hidden;text-overflow:ellipsis}}small{{color:#9daebe}}</style><h1>Feather.</h1><p>Одна активная страница. Меньше фоновой нагрузки.</p><form onsubmit="send('go:'+document.getElementById('q').value);return false"><input id="q" placeholder="Адрес или поисковый запрос" autofocus><button>Открыть</button></form><button onclick="send('new')">+ Вкладка</button><button onclick="send('close')">Закрыть вкладку</button><p>{items}</p><small>Ctrl+L — адрес и вкладки · Ctrl+T — новая вкладка · Ctrl+W — закрыть вкладку</small><script>function send(s){{window.ipc.postMessage(s)}}</script></html>"#)
}
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let event_loop=EventLoopBuilder::<Action>::with_user_event().build();
 let window=std::rc::Rc::new(WindowBuilder::new().with_title("Feather Browser").build(&event_loop)?);
 let home_window=window.clone(); let site_window=window.clone();
 let proxy=event_loop.create_proxy();
 let mut tabs=vec![String::from("https://duckduckgo.com/")]; let mut active=0usize;
 let mut local=true;
 let make_home=move |tabs:&[String],active:usize| -> wry::Result<WebView> {
  let p=proxy.clone();
  WebViewBuilder::new().with_html(home(tabs,active)).with_navigation_handler(|u|u=="about:blank").with_ipc_handler(move |r| {let s=r.body(); let a=if let Some(q)=s.strip_prefix("go:"){Action::Go(q.into())}else if let Some(i)=s.strip_prefix("switch:").and_then(|v|v.parse().ok()){Action::Switch(i)}else if s=="new"{Action::New}else if s=="close"{Action::Close}else{return};let _=p.send_event(a);}).build(&*home_window)
 };
 // Separate trusted home and untrusted site webviews: no IPC handler on sites.
 let make_site=move |u:&str| WebViewBuilder::new().with_url(u).with_navigation_handler(|u|Url::parse(&u).map(|x|matches!(x.scheme(),"http"|"https")).unwrap_or(false)).build(&*site_window);
 let mut view=Some(make_home(&tabs,active)?);
 let mut mods=tao::keyboard::ModifiersState::empty();
 event_loop.run(move |event,_,flow| {
  *flow=ControlFlow::Wait;
  let action=match event {
   Event::WindowEvent{event:WindowEvent::CloseRequested,..}=>{*flow=ControlFlow::Exit;return},
   Event::WindowEvent{event:WindowEvent::ModifiersChanged(m),..}=>{mods=m;return},
   Event::WindowEvent{event:WindowEvent::KeyboardInput{event,..},..} if event.state==ElementState::Pressed && mods.control_key()=>match event.physical_key {KeyCode::KeyL=>Some(Action::Home),KeyCode::KeyT=>Some(Action::New),KeyCode::KeyW=>Some(Action::Close),_=>None},
   Event::UserEvent(a)=>Some(a),_=>None};
  if let Some(a)=action {
   if !local {if let Some(v)=&view {if let Ok(u)=v.url(){tabs[active]=u;}}}
   drop(view.take());
   let result=match a {
    Action::Go(s)=>{tabs[active]=address(&s);local=false;make_site(&tabs[active])},
    Action::Switch(i) if i<tabs.len()=>{active=i;local=false;make_site(&tabs[active])},
    Action::New=>{tabs.push("https://duckduckgo.com/".into());active=tabs.len()-1;local=true;make_home(&tabs,active)},
    Action::Close=>{tabs.remove(active);if tabs.is_empty(){tabs.push("https://duckduckgo.com/".into());}active=active.min(tabs.len()-1);local=true;make_home(&tabs,active)},
    _=>{local=true;make_home(&tabs,active)}
   };match result {Ok(v)=>view=Some(v),Err(e)=>{eprintln!("{e}");*flow=ControlFlow::Exit;}}
  }
 });
}
