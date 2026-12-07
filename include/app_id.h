#pragma once
#include <QtCore/QString>
#include <QtGui/QGuiApplication>

// O app id do Wayland que o shell vê (ele o casa com o nosso .desktop).
inline void set_desktop_file_name(const QString &name)
{
    QGuiApplication::setDesktopFileName(name);
}
