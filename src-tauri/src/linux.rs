//! Linux window system quirks.

use gtk::{gdk, prelude::*};

/// Makes GTK prefer X11 (XWayland in a Wayland session) over Wayland.
///
/// Wayland has no way for a window to keep itself above others, so always on
/// top would silently do nothing. GTK falls back to the other backends if there
/// is no X server, and the `GDK_BACKEND` variable still takes precedence.
/// Must be called before GTK is initialized.
pub fn prefer_x11() {
    gdk::set_allowed_backends("x11,*");
}

/// Resets the font DPI to the CSS default of 96 on X11.
///
/// With display scaling, desktops raise `Xft.dpi` (e.g. 144 for 150%). WebKitGTK
/// multiplies all font sizes by it, also those in `vw`. The flip cards are sized
/// in `em` of such a font size, so they would no longer fit the window.
pub fn ignore_x11_font_dpi() {
    let is_x11 = gdk::Display::default().is_some_and(|d| d.backend().is_x11());
    if is_x11 && let Some(settings) = gtk::Settings::default() {
        // The unit is 1/1024 dots per inch.
        settings.set_gtk_xft_dpi(96 * 1024);
    }
}
