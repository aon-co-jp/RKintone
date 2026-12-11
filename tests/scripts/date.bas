' 日付関数の見本 / sample: date functions
Sub Main()
    Dim d As Date, e As Date, f As Date, g As Date
    d = DateSerial(2026, 1, 31)
    Debug.Print Year(d) & "/" & Month(d) & "/" & Day(d)
    e = DateSerial(2026, 2, 31)
    Debug.Print Month(e) & "-" & Day(e)
    f = DateAdd("d", 30, d)
    Debug.Print "f=" & Month(f) & "/" & Day(f)
    g = DateValue("2026-12-11")
    Debug.Print "day=" & (Weekday(g) - 1)
    Debug.Print "leap=" & Day(DateSerial(2024, 2, 29))
    rs!label = Year(g) & Month(g)
    rs!total = Day(DateSerial(2026, 12, 0))
    rs!tax = 0
End Sub
