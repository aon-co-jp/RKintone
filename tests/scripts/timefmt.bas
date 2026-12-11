' 時刻と数の Format / time and number Format
Sub Main()
    Dim t As String
    t = "2026-12-11 09:05:30"
    Debug.Print Hour(t) & ":" & Minute(t) & ":" & Second(t)
    Debug.Print Format(t, "yyyy/mm/dd hh:nn:ss")
    If Len(Now) = 19 Then Debug.Print "now ok"
    Debug.Print Format(1234567.891, "#,##0")
    Debug.Print Format(1234.5, "#,##0.00")
    Debug.Print Format(0.256, "0.0%")
    Debug.Print Format(7, "000")
    Debug.Print Format(-3.14159, "0.00")
    Debug.Print Format(2.5, "0")
    Debug.Print Format(1500, "¥#,##0")
    Debug.Print Format(1500, "#,##0円")
    Debug.Print Format(0.5, "#.##")
    rs!label = Format(rs!price * rs!qty, "#,##0")
End Sub
