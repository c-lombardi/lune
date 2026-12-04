#pragma once

#include <QtCore/QString>
#include <QtCore/qlogging.h>

#include "rust/cxx.h"

namespace lune {

// Qt's handler is a plain function pointer, so the Rust one it forwards to is
// kept here. The app has one forward; a later call can't replace it.
inline void installQtMessageHandler(
  rust::Fn<void(QtMsgType, const QMessageLogContext&, const QString&)> forward)
{
  static const auto stored = forward;
  qInstallMessageHandler([](QtMsgType type,
                            const QMessageLogContext& context,
                            const QString& message) {
    stored(type, context, message);
  });
}

}
