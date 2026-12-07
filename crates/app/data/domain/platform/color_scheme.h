#pragma once

#include <QtGui/QColor>
#include <QtGui/QGuiApplication>
#include <QtGui/QPalette>
#include <QtGui/QStyleHints>

namespace lune {

// Qt's own Fusion palette (qt_fusionPalette in qplatformtheme.cpp), which it
// uses when the platform theme has none.
inline QPalette fusionPalette(bool dark)
{
  const QColor windowText = dark ? QColor(240, 240, 240) : QColor(Qt::black);
  const QColor window = dark ? QColor(50, 50, 50) : QColor(239, 239, 239);
  const QColor light = window.lighter(150);
  const QColor mid = window.darker(130);
  const QColor midLight = mid.lighter(110);
  const QColor base = dark ? window.darker(140) : QColor(Qt::white);
  const QColor darkColor = window.darker(150);
  const QColor text = dark ? windowText : QColor(Qt::black);
  const QColor highlight(48, 140, 198);
  const QColor highlightedText = dark ? windowText : QColor(Qt::white);
  const QColor disabledText = dark ? QColor(130, 130, 130) : QColor(190, 190, 190);
  const QColor shadow = darkColor.darker(135);
  QColor placeholder = text;
  placeholder.setAlpha(128);

  QPalette palette(windowText, window, light, darkColor, mid, text, base);
  palette.setBrush(QPalette::Midlight, midLight);
  palette.setBrush(QPalette::Button, window);
  palette.setBrush(QPalette::Shadow, shadow);
  palette.setBrush(QPalette::HighlightedText, highlightedText);
  palette.setBrush(QPalette::Disabled, QPalette::Text, disabledText);
  palette.setBrush(QPalette::Disabled, QPalette::WindowText, disabledText);
  palette.setBrush(QPalette::Disabled, QPalette::ButtonText, disabledText);
  palette.setBrush(QPalette::Disabled, QPalette::Base, window);
  palette.setBrush(QPalette::Disabled, QPalette::Dark, QColor(209, 209, 209).darker(110));
  palette.setBrush(QPalette::Disabled, QPalette::Shadow, shadow.lighter(150));
  palette.setBrush(QPalette::Highlight, highlight);
  palette.setBrush(QPalette::Disabled, QPalette::Highlight, QColor(145, 145, 145));
  palette.setBrush(QPalette::Accent, highlight);
  palette.setBrush(QPalette::Disabled, QPalette::Accent, QColor(145, 145, 145));
  palette.setBrush(QPalette::ToolTipBase, window);
  palette.setBrush(QPalette::ToolTipText, windowText);
  palette.setBrush(QPalette::PlaceholderText, placeholder);
  if (dark) {
    palette.setBrush(QPalette::Link, highlight);
  }
  return palette;
}

// `setPalette`: for a platform theme that ignores the request.
inline void forceColorScheme(bool dark, bool setPalette)
{
  QGuiApplication::styleHints()->setColorScheme(dark ? Qt::ColorScheme::Dark
                                                     : Qt::ColorScheme::Light);
  if (setPalette) {
    QGuiApplication::setPalette(fusionPalette(dark));
  }
}

// A palette with no roles set gives back the platform's, which then follows
// the system's changes again.
inline void followSystemColorScheme(bool resetPalette)
{
  QGuiApplication::styleHints()->unsetColorScheme();
  if (resetPalette) {
    QGuiApplication::setPalette(QPalette());
  }
}

}
