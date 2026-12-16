//! Helpers of the write tests: the program's own scope and the token of a change.

use fs_settings::{NewValue, SettingKey, Settings, Surface, Writable, WriteAsk, WriteScope};
use fs_types::value_kind::Written;

use super::program;

pub fn own_scope() -> WriteScope {
    WriteScope::Program(program("tasks"))
}

pub fn token(
    settings: &Settings,
    key: &SettingKey,
    scope: &WriteScope,
    text: &str,
) -> Option<Writable> {
    let written = Written::new(text);
    Surface::own(settings)
        .writable(&WriteAsk::change(key, scope, NewValue::Set(&written)))
        .granted()
}
