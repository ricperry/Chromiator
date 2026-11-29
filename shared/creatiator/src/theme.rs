// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only bridge from GNOME and portal color-scheme preferences to GTK.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gio::prelude::*;
use glib::variant::ToVariant;
use gtk::{gio, glib};

/// Retains live system-preference subscriptions for the application lifetime.
pub struct SystemThemeBridge {
    _desktop_settings: Option<gio::Settings>,
    _portal: Rc<RefCell<Option<gio::DBusProxy>>>,
}

/// Follows GNOME and sandbox portal preferences without writing host settings.
///
/// Call on GTK's initialized main thread and retain the returned bridge for the
/// application lifetime. Missing schemas or portal services preserve GTK's fallback;
/// portal reads are asynchronous and have a 1,500 ms reply timeout. This function
/// never changes a document or writes GNOME/portal settings.
///
/// # Panics
/// Panics if GTK is not initialized on the calling thread.
pub fn inherit_system_color_scheme() -> SystemThemeBridge {
    let portal = Rc::new(RefCell::new(None));
    let desktop_settings = inherit_gnome_color_scheme();
    if std::env::var_os("FLATPAK_ID").is_some() || std::env::var_os("APPIMAGE").is_some() {
        subscribe_portal_color_scheme(&portal);
    }
    SystemThemeBridge {
        _desktop_settings: desktop_settings,
        _portal: portal,
    }
}

/// Reads the available GNOME schema and retains its color-scheme subscription.
/// Missing schemas or keys preserve the current GTK preference without writing settings.
fn inherit_gnome_color_scheme() -> Option<gio::Settings> {
    let schema_source = gio::SettingsSchemaSource::default()?;
    let schema = schema_source.lookup("org.gnome.desktop.interface", true)?;
    if !schema.has_key("color-scheme") {
        return None;
    }
    let settings = gio::Settings::new_full(&schema, None::<&gio::SettingsBackend>, None::<&str>);
    apply_gnome(&settings);
    settings.connect_changed(Some("color-scheme"), move |settings, _| {
        apply_gnome(settings)
    });
    Some(settings)
}

/// Starts a bounded asynchronous portal read and retains live preference signals.
/// A signal received during the read takes precedence over the initial reply;
/// the weak storage reference prevents the task from retaining the bridge itself.
fn subscribe_portal_color_scheme(storage: &Rc<RefCell<Option<gio::DBusProxy>>>) {
    let weak = Rc::downgrade(storage);
    glib::MainContext::default().spawn_local(async move {
        let Ok(proxy) = gio::DBusProxy::for_bus_future(
            gio::BusType::Session,
            gio::DBusProxyFlags::DO_NOT_LOAD_PROPERTIES,
            None,
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
        )
        .await
        else {
            return;
        };
        let changed = Arc::new(AtomicBool::new(false));
        let signal_changed = Arc::clone(&changed);
        proxy.connect_g_signal(move |_, _, signal, parameters| {
            let Some((namespace, key, value)) = parameters.get::<(String, String, glib::Variant)>()
            else {
                return;
            };
            if signal == "SettingChanged"
                && namespace == "org.freedesktop.appearance"
                && key == "color-scheme"
                && let Some(preference) = portal_preference(&value)
            {
                signal_changed.store(true, Ordering::Relaxed);
                apply_preference(preference);
            }
        });
        let reply = proxy
            .call_future(
                "ReadOne",
                Some(&("org.freedesktop.appearance", "color-scheme").to_variant()),
                gio::DBusCallFlags::NONE,
                1500,
            )
            .await;
        let Some(storage) = weak.upgrade() else {
            return;
        };
        if !changed.load(Ordering::Relaxed)
            && let Ok(reply) = reply
            && let Some((value,)) = reply.get::<(glib::Variant,)>()
            && let Some(preference) = portal_preference(&value)
        {
            apply_preference(preference);
        }
        *storage.borrow_mut() = Some(proxy);
    });
}

const INTERFACE_SCHEME: &str = "gtk-interface-color-scheme";
const LEGACY_DARK: &str = "gtk-application-prefer-dark-theme";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Preference {
    System,
    Dark,
    Light,
}

fn portal_preference(value: &glib::Variant) -> Option<Preference> {
    value.get::<u32>().map(|value| match value {
        1 => Preference::Dark,
        2 => Preference::Light,
        _ => Preference::System,
    })
}

fn apply_gnome(settings: &gio::Settings) {
    apply_preference(match settings.string("color-scheme").as_str() {
        "prefer-dark" => Preference::Dark,
        "prefer-light" => Preference::Light,
        _ => Preference::System,
    });
}

fn apply_preference(preference: Preference) {
    let Some(settings) = gtk::Settings::default() else {
        return;
    };
    // Look up the enum at runtime so the same binary also runs on GTK 4.12.
    if let Some(property) = settings.find_property(INTERFACE_SCHEME) {
        let nick = match preference {
            Preference::Dark => "dark",
            Preference::Light => "light",
            Preference::System => {
                settings.reset_property(INTERFACE_SCHEME);
                return;
            }
        };
        if let Some(value) = glib::EnumClass::with_type(property.value_type())
            .and_then(|class| class.to_value_by_nick(nick))
        {
            settings.set_property_from_value(INTERFACE_SCHEME, &value);
        }
    } else if preference == Preference::System {
        settings.reset_property(LEGACY_DARK);
    } else {
        settings.set_gtk_application_prefer_dark_theme(preference == Preference::Dark);
    }
}

/// Reports whether GTK's interface color preference is explicitly dark.
/// This reads the available settings property on both GTK 4.12 and 4.20+.
pub fn prefers_dark(settings: &gtk::Settings) -> bool {
    if settings.find_property(INTERFACE_SCHEME).is_some() {
        glib::EnumValue::from_value(&settings.property_value(INTERFACE_SCHEME))
            .is_some_and(|(_, value)| value.nick() == "dark")
    } else {
        settings.is_gtk_application_prefer_dark_theme()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_preferences_release_the_override_for_default_and_ignore_bad_types() {
        for (code, expected) in [
            (0_u32, Preference::System),
            (1, Preference::Dark),
            (2, Preference::Light),
            (99, Preference::System),
        ] {
            assert_eq!(portal_preference(&code.to_variant()), Some(expected));
        }
        assert_eq!(portal_preference(&"dark".to_variant()), None);
    }

    #[test]
    fn portal_read_reply_preserves_nested_variant_type() {
        let reply = (1_u32.to_variant(),).to_variant();
        let preference = reply
            .get::<(glib::Variant,)>()
            .and_then(|(value,)| portal_preference(&value));
        assert_eq!(preference, Some(Preference::Dark));
    }

    #[test]
    #[ignore = "requires an isolated GTK display and GSETTINGS_BACKEND=memory"]
    fn desktop_changes_restore_the_system_scheme() {
        assert_eq!(std::env::var("GSETTINGS_BACKEND").as_deref(), Ok("memory"));
        gtk::init().unwrap();
        let gtk_settings = gtk::Settings::default().unwrap();
        let baseline = prefers_dark(&gtk_settings);
        let _bridge = inherit_system_color_scheme();
        let desktop = gio::Settings::new("org.gnome.desktop.interface");
        for (setting, expected) in [
            ("prefer-dark", true),
            ("prefer-light", false),
            ("prefer-dark", true),
            ("default", baseline),
        ] {
            desktop.set_string("color-scheme", setting).unwrap();
            let context = glib::MainContext::default();
            while context.iteration(false) {}
            assert_eq!(prefers_dark(&gtk_settings), expected, "{setting}");
        }
    }
}
