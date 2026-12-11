' DateAdd の時・分・秒と名前の書式 / DateAdd hours, minutes, seconds and named formats
Sub Main()
    Dim t As String
    t = "2026-12-31 23:30:00"
    Debug.Print DateAdd("n", 45, t)
    Debug.Print DateAdd("h", -24, t)
    Debug.Print DateAdd("s", 90, "2026-12-11")
    Debug.Print Format(1234.5, "Currency")
    Debug.Print Format(1234.5, "Standard")
    Debug.Print Format(3.14159, "Fixed")
    Debug.Print Format(0.125, "Percent")
    Debug.Print Format(t, "Short Date")
    Debug.Print Format(t, "Long Time")
    Debug.Print Format(t, "Short Time")
    rs!label = Format(rs!price * rs!qty, "Currency")
End Sub
