' Select Case と On Error Resume Next の見本 / sample: Select Case and On Error Resume Next
Sub Main()
    Dim a(1) As Double
    Dim grade As String, msg As String, n As Double
    n = rs!qty
    Select Case n
        Case 1 To 3
            grade = "S"
        Case 4, 5
            grade = "M"
        Case Is >= 9
            grade = "L"
        Case Else
            grade = "?"
    End Select
    Debug.Print "grade=" & grade
    Select Case rs!name
        Case "gadget"
            msg = "g"
        Case "widget"
            msg = "w"
    End Select
    On Error Resume Next
    If n > 5 Then
        Err.Raise 5, , "big"
        Debug.Print "after raise"
    End If
    If Err.Number <> 0 Then
        Debug.Print "caught " & Err.Description
    End If
    Err.Clear
    a(5) = 1
    Debug.Print "err=" & Err.Number
    Err.Clear
    a(1) = 2
    Debug.Print "err=" & Err.Number & " a1=" & a(1)
    rs!label = grade & msg
    rs!tax = a(1)
    rs!total = n
End Sub
