' 文字列関数の見本 / sample: string functions
Sub Main()
    Dim s As String, p As Double
    s = rs!name & "-" & "日本語abc"
    Debug.Print Left(s, 3)
    Debug.Print Right(s, 3)
    Debug.Print Mid(s, 8, 2)
    Debug.Print Mid(s, 10)
    p = InStr(s, "本")
    Debug.Print "p=" & p
    Debug.Print "q=" & InStr(3, s, "x")
    Debug.Print Replace(s, "-", "_")
    Debug.Print Left(s, 100)
    Select Case Left(s, 1)
        Case "w"
            Debug.Print "starts with w"
        Case Else
            Debug.Print "other"
    End Select
    rs!label = Replace(UCase(Left(s, 6)), "G", "g")
    rs!total = InStr(s, "abc")
    rs!tax = Len(Mid(s, 8))
End Sub
