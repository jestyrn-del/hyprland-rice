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
        sddm.login(user.editText.trim(), password.text, sessions.currentValue)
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
    // The greeter expects an index in the original SDDM model.
    ComboBox {
        id: source
        visible: false
        model: sessionModel
        textRole: "name"
        onCountChanged: Qt.callLater(root.refreshSessions)
    }
    function refreshSessions() {
        let rows = []
        let preferred = -1
        let software = -1
        for (let i = 0; i < source.count; ++i) {
            const name = source.textAt(i)
            if (/canvas/i.test(name)) continue
            if (i === sessionModel.lastIndex) preferred = rows.length
            if (name === "Hyprland (VirtualBox, software)") software = rows.length
            rows.push({ label: name, original: i })
        }
        sessions.model = rows
        sessions.currentIndex = preferred >= 0 ? preferred : software >= 0 ? software : rows.length ? 0 : -1
    }
    component Action: Button {
        height: 38
        font.pixelSize: 14
        palette.buttonText: "#e4edf7"
        background: Rectangle {
            color: parent.hovered || parent.activeFocus ? "#365868" : "#ec101620"
            radius: height / 2
            border.color: "#34495d"
        }
    }
    component Island: Rectangle {
        color: "#f0101620"
        radius: height / 2
        border.color: "#435364"
    }
    component Selector: ComboBox {
        height: 42
        font.pixelSize: 14
        enabled: !root.busy
        palette.text: "#e4edf7"
        palette.buttonText: "#e4edf7"
        palette.window: "#1b2635"
        palette.base: "#1b2635"
        palette.highlight: "#365868"
        indicator: Text {
            x: parent.width - 30
            anchors.verticalCenter: parent.verticalCenter
            text: "▾"
            color: "#6ce1ca"
            font.pixelSize: 18
        }
        background: Island { border.color: parent.activeFocus ? "#6ce1ca" : "#435364" }
    }
    Island {
        anchors { left: parent.left; top: parent.top; margins: 22 }
        width: 168
        height: 38
        Text {
            anchors.centerIn: parent
            text: "ARCH   /   HYPRLAND"
            font { pixelSize: 11; letterSpacing: 1.5; bold: true }
            color: "#6ce1ca"
        }
    }
    Selector {
        id: sessions
        anchors { right: parent.right; top: parent.top; margins: 20 }
        width: Math.min(310, root.width - 224)
        textRole: "label"
        valueRole: "original"
        Accessible.name: "Сессия"
        contentItem: Text {
            leftPadding: 14
            rightPadding: 32
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
            color: "#e4edf7"
            text: sessions.currentIndex < 0 ? "Нет доступных сессий" : sessions.currentText
        }
    }
    Column {
        anchors.centerIn: parent
        width: Math.min(350, root.width - 40)
        spacing: 12
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Qt.formatTime(root.now, "HH:mm")
            color: "#f4f8ff"
            font { pixelSize: Math.min(96, root.height * 0.13); weight: Font.Light; family: "Noto Sans" }
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: root.now.toLocaleDateString(Qt.locale("ru_RU"), "dddd, d MMMM")
            color: "#87f0db"
            font { pixelSize: 17; letterSpacing: 0.6 }
            bottomPadding: 18
        }
        Selector {
            id: user
            width: parent.width
            height: 48
            editable: true
            model: userModel
            textRole: "name"
            contentItem: TextField {
                text: user.editText
                placeholderText: "Пользователь"
                placeholderTextColor: "#aebfd0"
                color: "#e4edf7"
                leftPadding: 15
                rightPadding: 32
                background: null
                verticalAlignment: Text.AlignVCenter
                font.pixelSize: 16
                selectByMouse: true
            }
            onEditTextChanged: if (password) password.clear()
            onAccepted: password.forceActiveFocus()
            onActivated: password.forceActiveFocus()
            Accessible.name: "Пользователь"
        }
        Island {
            height: 54
            width: parent.width
            border.color: password.activeFocus ? "#6ce1ca" : "#435364"
            TextField {
                id: password
                anchors { left: parent.left; right: submit.left; verticalCenter: parent.verticalCenter }
                echoMode: TextInput.Password
                font.pixelSize: 16
                leftPadding: 20
                color: "#e4edf7"
                placeholderTextColor: "#aebfd0"
                readOnly: root.busy
                background: null
                placeholderText: "Пароль"
                onAccepted: root.login()
            }
            Button {
                id: submit
                anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
                height: 42
                width: 90
                enabled: !root.busy && user.editText.trim().length > 0 && sessions.currentIndex >= 0
                text: "Войти"
                font { bold: true; pixelSize: 14 }
                palette.buttonText: "#101620"
                background: Rectangle {
                    color: parent.hovered || parent.activeFocus ? "#94f5df" : "#6ce1ca"
                    radius: 21
                }
                onClicked: root.login()
            }
        }
        Text { id: message; anchors.horizontalCenter: parent.horizontalCenter; height: 18; color: "#ff9aab"; font.pixelSize: 13 }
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
        refreshSessions()
        const previous = user.find(userModel.lastUser || "", Qt.MatchExactly)
        user.currentIndex = previous >= 0 ? previous : (user.count ? 0 : -1)
        if (user.currentIndex >= 0) user.editText = user.textAt(user.currentIndex)
        if (user.editText.length) password.forceActiveFocus()
        else user.forceActiveFocus()
    }
}
