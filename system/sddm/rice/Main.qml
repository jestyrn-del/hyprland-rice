import QtQuick
import QtQuick.Controls.Basic

Rectangle {
    id: root
    width: 1280
    height: 720
    color: "#101620"
    property bool busy: false
    property date now: new Date()
    Timer { interval: 1000; repeat: true; running: true; onTriggered: root.now = new Date() }

    Image {
        anchors.fill: parent
        source: "Mountain.jpg"
        fillMode: Image.PreserveAspectCrop
        opacity: 0.74
    }
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: "#40101620" }
            GradientStop { position: 1; color: "#ce101620" }
        }
    }

    function login() {
        if (busy || !user.editText.trim() || sessions.currentIndex < 0) return
        busy = true
        message.text = "Проверка…"
        sddm.login(user.editText.trim(), password.text, sessions.currentIndex)
    }
    Connections {
        target: sddm
        function onLoginFailed() {
            root.busy = false
            message.text = "Не удалось войти. Проверьте данные."
            password.clear()
            password.forceActiveFocus()
        }
    }
    component Field: TextField {
        width: parent.width
        height: 44
        leftPadding: 16
        font.pixelSize: 16
        color: "#e4edf7"
        placeholderTextColor: "#aebfd0"
        selectionColor: "#366a70"
        readOnly: root.busy
        background: Rectangle {
            radius: 14
            color: "#1b2635"
            border.color: parent.activeFocus ? "#6ce1ca" : "#34495d"
        }
    }
    component Action: Button {
        height: 40
        font.pixelSize: 14
        palette.buttonText: "#e4edf7"
        background: Rectangle {
            color: parent.hovered || parent.activeFocus ? "#365868" : "#dc1b2635"
            radius: 13
        }
    }
    Text {
        anchors { left: parent.left; top: parent.top; margins: 26 }
        text: "ARCH   /   HYPRLAND"
        font { pixelSize: 13; letterSpacing: 2; bold: true }
        color: "#6ce1ca"
    }
    Rectangle {
        anchors.centerIn: parent
        width: Math.min(396, parent.width - 32)
        height: form.height + 48
        color: "#e8101620"
        border.color: "#435364"
        radius: 26
        Column {
            id: form
            anchors.centerIn: parent
            width: parent.width - 56
            spacing: 10
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: Qt.formatTime(root.now, "HH:mm")
                color: "#e4edf7"
                font { pixelSize: 62; weight: Font.Light }
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: root.now.toLocaleDateString(Qt.locale("ru_RU"), "dddd, d MMMM")
                color: "#6ce1ca"
                font.pixelSize: 16
                bottomPadding: 12
            }
            ComboBox {
                id: user
                width: parent.width
                height: 44
                editable: true
                enabled: !root.busy
                model: userModel
                textRole: "name"
                palette.text: "#e4edf7"
                palette.buttonText: "#e4edf7"
                palette.window: "#1b2635"
                palette.base: "#1b2635"
                background: Rectangle {
                    radius: 14
                    color: "#1b2635"
                    border.color: user.activeFocus ? "#6ce1ca" : "#34495d"
                }
                onEditTextChanged: if (password) password.clear()
                onAccepted: password.forceActiveFocus()
                onActivated: password.forceActiveFocus()
                Accessible.name: "Пользователь"
            }
            Field {
                id: password
                echoMode: TextInput.Password
                placeholderText: "Пароль"
                onAccepted: root.login()
            }
            ComboBox {
                id: sessions
                width: parent.width
                height: 40
                model: sessionModel
                textRole: "name"
                currentIndex: Math.max(0, sessionModel.lastIndex)
                palette.buttonText: "#d8e6f4"
                palette.text: "#d8e6f4"
                palette.window: "#1b2635"
                palette.base: "#1b2635"
                background: Rectangle { radius: 13; color: "#1b2635" }
            }
            Button {
                width: parent.width
                height: 44
                enabled: !root.busy && user.editText.trim().length > 0 && sessions.currentIndex >= 0
                text: "Войти"
                font { bold: true; pixelSize: 16 }
                palette.buttonText: "#101620"
                background: Rectangle {
                    color: parent.hovered || parent.activeFocus ? "#94f5df" : "#6ce1ca"
                    radius: 14
                }
                onClicked: root.login()
            }
            Text { id: message; height: 18; color: "#ff9aab"; font.pixelSize: 13 }
        }
    }
    Row {
        anchors { bottom: parent.bottom; horizontalCenter: parent.horizontalCenter; bottomMargin: 14 }
        spacing: 10
        Action {
            visible: keyboard.layouts.length > 1
            text: keyboard.layouts.length ? keyboard.layouts[keyboard.currentLayout].shortName : ""
            onClicked: keyboard.currentLayout = (keyboard.currentLayout + 1) % keyboard.layouts.length
        }
        Action { visible: sddm.canReboot; text: "Перезапуск"; onClicked: sddm.reboot() }
        Action { visible: sddm.canPowerOff; text: "Выключить"; onClicked: sddm.powerOff() }
    }
    Component.onCompleted: {
        const previous = user.find(userModel.lastUser || "", Qt.MatchExactly)
        user.currentIndex = previous >= 0 ? previous : (user.count ? 0 : -1)
        if (user.currentIndex >= 0) user.editText = user.textAt(user.currentIndex)
        if (user.editText.length) password.forceActiveFocus()
        else user.forceActiveFocus()
    }
}
