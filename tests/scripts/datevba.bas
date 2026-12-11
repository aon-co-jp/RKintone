' VBA だけの日付関数 / VBA-only date functions (DateAdd month end, DateDiff, Format, Date)
Sub Main()
    Dim d As Date, x As Date
    d = DateSerial(2026, 1, 31)
    Debug.Print Format(DateAdd("m", 1, d), "yyyy/mm/dd")
    Debug.Print Format(DateAdd("m", 1, DateSerial(2024, 1, 31)), "yyyy年m月d日")
    Debug.Print DateAdd("yyyy", -1, "2024/02/29")
    Debug.Print DateDiff("d", "2026-01-01", "2026-12-11")
    Debug.Print DateDiff("m", "2026-01-31", "2026-02-01")
    Debug.Print DateDiff("yyyy", "2025-12-31", "2026-01-01")
    If Len(Date) = 10 Then Debug.Print "today ok"
    On Error Resume Next
    x = DateValue("2026-02-30")
    Debug.Print "err=" & Err.Number
    rs!label = Format(d, "yyyymmdd")
End Sub
