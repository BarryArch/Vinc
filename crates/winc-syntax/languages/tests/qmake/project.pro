# Qt project file
TEMPLATE = app
TARGET = FSysServJson

QT += core gui widgets sql xml concurrent
CONFIG += c++17 console
CONFIG -= app_bundle

win32 {
    DEFINES += WIN32 _UNICODE UNICODE
    LIBS += -luser32
} else:unix {
    DEFINES += Q_OS_UNIX
}

INCLUDEPATH += $$PWD/include $$PWD/../sdk
SOURCES += \
    main.cpp \
    $$files(src/*.cpp)
HEADERS += $$PWD/include/app.h

!exists($$PWD/config.ini) {
    message("no config: $$PWD/config.ini")
}

include(vendor/vendor.pri)
