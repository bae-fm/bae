//! The size the main window takes as a library opens, on displays of different sizes.

use bae_gpui::MainWindow;
use gpui::{px, size};

#[test]
fn roomy_display() {
    assert_eq!(MainWindow::size_fitting(size(px(2560.), px(1410.))), MainWindow::DEFAULT_SIZE);
}

/// A 1024 by 768 screen, less its taskbar.
#[test]
fn small_display() {
    let area = size(px(1024.), px(675.));
    assert_eq!(MainWindow::size_fitting(area), area);
}

#[test]
fn display_smaller_than_the_minimum() {
    assert_eq!(MainWindow::size_fitting(size(px(800.), px(500.))), MainWindow::MIN_SIZE);
}
