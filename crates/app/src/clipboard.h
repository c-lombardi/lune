#pragma once

#include <QtCore/QString>
#include <QtGui/QClipboard>
#include <QtGui/QGuiApplication>

namespace lune {

inline void setClipboardText(const QString& text)
{
  QGuiApplication::clipboard()->setText(text);
}

}
