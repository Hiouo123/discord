//! Discord's "Multi-Factor Authentication" prompt: for a request Discord
//! holds back until this account confirms, with a code from an
//! authenticator app or a text, the password, or a backup code; then the
//! request goes again. Cancelling fails the request. The core keeps the
//! prompts (`AppState::mfa`); this is their view.

use std::time::Duration;

use iced::{
    Alignment, Element, Length, Task,
    widget::{Space, column, operation, row, text},
};
use yapfast_core::{
    application::{Action, Application},
    chat::MfaMethod,
};

use crate::{
    after,
    app::Message,
    controls::{Item, Kind, Light, action, field},
    ctx::{Ctx, Cx},
    dialog::dialog,
    fonts::BOLD,
    pictures::Icon,
};

/// The prompt's field, for focus and the tests.
pub const CODE: &str = "mfa-code";

/// How long Discord's warning before a backup code holds its button back.
const WAIT: u32 = 10;

/// What's done in the prompt.
#[derive(Clone, Debug)]
pub enum Event {
    /// Use a method, or with none list them ("Verify with something else").
    Choose(Option<MfaMethod>),
    Write(String),
    Resend,
    Confirm,
    Cancel,
    /// A second of the warning's wait went by, for the prompt by its id.
    Tick(u64),
}

/// The warning's wait: which prompt's warning it counts for, and the
/// seconds left.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wait {
    pub prompt: Option<u64>,
    pub left: u32,
}

/// What the window keeps of the core's prompts: the one shown, by its id
/// and method, and its warning's wait.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mfa {
    shown: Option<(u64, Option<MfaMethod>)>,
    pub wait: Wait,
}

impl Mfa {
    pub fn update(&mut self, event: Event, cx: &mut Cx<'_>) -> Task<Message> {
        let action = match event {
            Event::Choose(method) => Action::ChooseMfa(method),
            Event::Write(code) => Action::WriteMfa(code),
            Event::Resend => Action::ResendMfa,
            Event::Confirm => Action::ConfirmMfa,
            Event::Cancel => Action::CancelMfa,
            Event::Tick(id) => {
                if self.wait.prompt == Some(id) && self.wait.left > 0 {
                    self.wait.left -= 1;
                    if self.wait.left > 0 {
                        return after(Duration::from_secs(1), Message::Mfa(Event::Tick(id)));
                    }
                }
                return Task::none();
            }
        };
        cx.dispatch(action);
        Task::none()
    }

    /// Takes in a prompt shown or changed: its field takes the keys, and
    /// the warning before a backup code starts its ten seconds, each time
    /// it shows. Nothing counts while no warning shows.
    pub fn sync(&mut self, app: &Application) -> Task<Message> {
        let Some(prompt) = app.mfa_prompt() else {
            self.wait = Wait::default();
            self.shown = None;
            return Task::none();
        };
        let mut tasks = Vec::new();
        let shown = (prompt.id, prompt.method);
        if self.shown != Some(shown) {
            self.shown = Some(shown);
            tasks.push(if prompt.method.is_some() && !prompt.warning() {
                operation::focus(CODE)
            } else {
                operation::focus(crate::app::NOBODY)
            });
        }
        if prompt.warning() {
            if self.wait.prompt != Some(prompt.id) {
                self.wait = Wait {
                    prompt: Some(prompt.id),
                    left: WAIT,
                };
                tasks.push(after(
                    Duration::from_secs(1),
                    Message::Mfa(Event::Tick(prompt.id)),
                ));
            }
        } else {
            self.wait = Wait::default();
        }
        Task::batch(tasks)
    }
}

/// The prompt over the dimmed window, while the core has one.
pub fn view<'a>(mfa: &'a Mfa, cx: Ctx<'a>) -> Option<Element<'a, Message>> {
    let prompt = cx.app.mfa_prompt()?;
    let theme = cx.look.theme;
    let choices: Vec<MfaMethod> = prompt.usable().collect();
    let listing = prompt.method.is_none() && !choices.is_empty();
    let warning = prompt.warning();
    let (words, placeholder) = match prompt.method {
        Some(MfaMethod::App) => (
            "輸入驗證器應用程式中的 6 位數代碼。".to_owned(),
            "6 位數代碼",
        ),
        Some(MfaMethod::Sms) => (
            match &prompt.phone {
                Some(phone) => format!("輸入 Discord 傳送到 {phone} 的 6 位數代碼。"),
                None => "Discord 正在將代碼傳送到你的手機。".to_owned(),
            },
            "6 位數代碼",
        ),
        Some(MfaMethod::Password) => ("輸入你的密碼。".to_owned(), "密碼"),
        Some(MfaMethod::Backup) => (
            "輸入你的其中一組 8 位數備用代碼。每組代碼只能使用一次。".to_owned(),
            "備用代碼",
        ),
        Some(MfaMethod::Passkey) | None => (
            "Discord 要求使用通行金鑰或安全金鑰，但 Yapfast 無法使用。請在 \
             Discord 應用程式中確認，然後再試一次。"
                .to_owned(),
            "",
        ),
    };
    let note = |words: String| text(words).size(13).color(theme.muted).width(Length::Fill);
    let close = cx
        .look
        .icon_button(Icon::X, "取消", Message::Mfa(Event::Cancel));
    let mut body = column![
        row![
            text("多重要素驗證")
                .size(18)
                .font(BOLD)
                .color(theme.text)
                .width(Length::Fill),
            close
        ]
        .align_y(Alignment::Center)
    ]
    .spacing(12)
    .padding(20);
    if listing {
        let mut list = column![note("選擇確認身分的方式。".into())].spacing(2);
        for method in &choices {
            let label = match method {
                MfaMethod::App => "使用你的驗證器應用程式",
                MfaMethod::Sms => "使用傳送到手機的代碼",
                MfaMethod::Password => "使用你的密碼",
                MfaMethod::Backup => "使用備用代碼",
                MfaMethod::Passkey => "使用通行金鑰或安全金鑰",
            };
            list = list.push(cx.look.menu_item(
                Item {
                    label: label.into(),
                    icon: None,
                    danger: false,
                    slot: true,
                    disabled: false,
                    subtitle: None,
                    check: crate::controls::Check::None,
                },
                Light::Pointer,
                Message::Mfa(Event::Choose(Some(*method))),
            ));
        }
        body = body.push(list);
    }
    if warning {
        body = body.push(
            text("慢著！你確定嗎？")
                .size(16)
                .font(BOLD)
                .color(theme.text),
        );
        body = body.push(note(
            "每組備用代碼只能使用一次，是用來在緊急情況下存取\
             你的帳號！"
                .into(),
        ));
        if choices.len() > 1 {
            body = body.push(note(
                "如果你能使用其他任何驗證方式，請選擇「改用其他方式驗證」\
                 以返回。"
                    .into(),
            ));
        }
        let left = mfa.wait.left;
        body = body.push(note(if left > 0 {
            format!(
                "如果你無法使用其他任何驗證方式，下方的按鈕將在 \
                 {left} 秒後啟用。"
            )
        } else {
            "如果你無法使用其他任何驗證方式，請使用下方的另一個按鈕\
             繼續。"
                .to_owned()
        }));
        body = body.push(
            action(
                theme,
                "我確定，使用備用代碼",
                Kind::Primary,
                (left == 0).then_some(Message::Mfa(Event::Confirm)),
            )
            .wide(36.0),
        );
    }
    let asks = !listing && !warning;
    if asks {
        body = body.push(note(words));
        if !placeholder.is_empty() {
            let mut code = field(
                theme,
                CODE,
                placeholder,
                &prompt.code,
                prompt.method == Some(MfaMethod::Password),
                !prompt.busy,
            )
            .size(15)
            .padding([8, 10]);
            if !prompt.busy {
                code = code.on_input(|code| Message::Mfa(Event::Write(code)));
                if prompt.ready() {
                    code = code.on_submit(Message::Mfa(Event::Confirm));
                }
            }
            body = body.push(code);
        }
    }
    if let Some(error) = &prompt.error {
        body = body.push(crate::form::error(theme, error.clone()).width(Length::Fill));
    }
    let open = !prompt.busy;
    let mut buttons = row![].spacing(8).align_y(Alignment::Center);
    if !listing && choices.len() > 1 {
        buttons = buttons.push(action(
            theme,
            "改用其他方式驗證",
            Kind::Ghost,
            open.then_some(Message::Mfa(Event::Choose(None))),
        ));
    }
    if !listing && prompt.method == Some(MfaMethod::Sms) && prompt.phone.is_some() {
        buttons = buttons.push(action(
            theme,
            "重新傳送代碼",
            Kind::Ghost,
            open.then_some(Message::Mfa(Event::Resend)),
        ));
    }
    buttons = buttons.push(Space::new().width(Length::Fill));
    buttons = buttons.push(action(
        theme,
        "取消",
        Kind::Ghost,
        Some(Message::Mfa(Event::Cancel)),
    ));
    if asks && !placeholder.is_empty() {
        buttons = buttons.push(action(
            theme,
            if prompt.busy {
                "確認中..."
            } else {
                "確認"
            },
            Kind::Primary,
            prompt.ready().then_some(Message::Mfa(Event::Confirm)),
        ));
    }
    body = body.push(buttons);
    let width = (cx.look.window.width - 48.0).min(440.0);
    Some(dialog(theme, body.into(), width, Message::Nothing))
}
