#pragma once

#include <QtCore/QByteArray>
#include <QtCore/QCoreApplication>
#include <QtCore/QDeadlineTimer>
#include <QtCore/QString>
#include <QtGui/QGuiApplication>
#include <QtGui/QWindow>
#include <QtNetwork/QLocalServer>
#include <QtNetwork/QLocalSocket>

#ifdef Q_OS_WIN
#ifndef NOMINMAX
#define NOMINMAX
#endif
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>
// Rust doesn't link user32 itself.
#pragma comment(lib, "user32")
#endif

namespace lune {

// A message is lines ending in an empty line: "raise", then optionally
// "token=<activation token>". Unknown lines are ignored, so later versions
// can add their own.
namespace single_instance {
inline const QByteArray end = "\n\n";
inline const QByteArray reply = "ok\n";
inline const QByteArray tokenKey = "token=";
constexpr qsizetype maxMessageBytes = 64 * 1024;
constexpr int replyTimeoutMs = 1000;

inline QByteArray message(const QString& token)
{
  QByteArray message = "raise\n";
  const QByteArray line = token.toUtf8();
  if (!line.isEmpty() && !line.contains('\n')) {
    message += tokenKey + line + '\n';
  }
  return message + '\n';
}

inline QByteArray token(const QByteArray& message)
{
  for (const QByteArray& line : message.split('\n')) {
    if (line.startsWith(tokenKey)) {
      return line.mid(tokenKey.size());
    }
  }
  return {};
}

inline void raiseWindows(const QByteArray& token)
{
  // Assumed, to be confirmed on GNOME: Qt's Wayland plugin looks for this
  // variable in requestActivate and activates with it, so the compositor
  // focuses a window another process asked for. It's removed afterwards
  // either way, so it never reaches programs Lune starts.
  const bool forwardToken =
    !token.isEmpty() && QGuiApplication::platformName() == QLatin1String("wayland");
  if (forwardToken) {
    qputenv("XDG_ACTIVATION_TOKEN", token);
  }
  for (QWindow* window : QGuiApplication::topLevelWindows()) {
    if (!window->isVisible() || window->transientParent()) {
      continue;
    }
    window->setWindowStates(window->windowStates() & ~Qt::WindowMinimized);
    window->raise();
    window->requestActivate();
  }
  if (forwardToken) {
    qunsetenv("XDG_ACTIVATION_TOKEN");
  }
}

// Windows lets only the launched process take the foreground; without
// passing that on, the running app's taskbar button would just flash.
inline void allowServerToTakeFocus([[maybe_unused]] const QLocalSocket& socket)
{
#ifdef Q_OS_WIN
  ULONG pid = 0;
  const auto pipe = reinterpret_cast<HANDLE>(socket.socketDescriptor());
  if (GetNamedPipeServerProcessId(pipe, &pid)) {
    AllowSetForegroundWindow(pid);
  }
#endif
}
}

// True only when the running app answers: a hung one's socket still accepts
// connections on Unix.
inline bool sendToRunning(const QString& name, const QString& token)
{
  QLocalSocket socket;
  QDeadlineTimer deadline(single_instance::replyTimeoutMs);
  socket.connectToServer(name);
  if (!socket.waitForConnected(deadline.remainingTime())) {
    return false;
  }
  single_instance::allowServerToTakeFocus(socket);
  socket.write(single_instance::message(token));
  if (!socket.waitForBytesWritten(deadline.remainingTime()) && socket.bytesToWrite() > 0) {
    return false;
  }
  while (socket.bytesAvailable() < single_instance::reply.size()) {
    if (!socket.waitForReadyRead(deadline.remainingTime())) {
      return false;
    }
  }
  return socket.read(single_instance::reply.size()) == single_instance::reply;
}

// Any socket left at `name` is a crashed app's: the caller holds the
// library's lock. Returns why it couldn't listen, or nothing.
inline QString listen(const QString& name)
{
  QLocalServer::removeServer(name);
  auto* server = new QLocalServer(QCoreApplication::instance());
  server->setSocketOptions(QLocalServer::UserAccessOption);
  if (!server->listen(name)) {
    QString error = server->errorString();
    delete server;
    return error;
  }
  QObject::connect(server, &QLocalServer::newConnection, server, [server] {
    while (QLocalSocket* socket = server->nextPendingConnection()) {
      QObject::connect(socket, &QLocalSocket::disconnected, socket, &QObject::deleteLater);
      QObject::connect(socket, &QLocalSocket::readyRead, socket, [socket] {
        if (socket->bytesAvailable() > single_instance::maxMessageBytes) {
          socket->abort();
          return;
        }
        if (!socket->peek(socket->bytesAvailable()).endsWith(single_instance::end)) {
          return;
        }
        const QByteArray message = socket->readAll();
        socket->write(single_instance::reply);
        socket->disconnectFromServer();
        single_instance::raiseWindows(single_instance::token(message));
      });
    }
  });
  return {};
}

}
