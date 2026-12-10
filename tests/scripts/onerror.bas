' On Error の見本 / sample: On Error GoTo
Function SafeDiv(ByVal a As Double, ByVal b As Double) As Double
    On Error GoTo Fail
    If b = 0 Then
        Err.Raise 11, , "Division by zero"
    End If
    SafeDiv = a / b
    Exit Function
Fail:
    Debug.Print "error " & Err.Number & ": " & Err.Description
    SafeDiv = -1
End Function

Sub Main()
    Dim a(2) As Double
    On Error GoTo Handler
    rs!tax = SafeDiv(rs!price, 0)
    rs!total = SafeDiv(rs!price, 4)
    Debug.Print "before"
    a(5) = 1
    Debug.Print "not reached"
    Exit Sub
Handler:
    Debug.Print "caught " & Err.Number
    rs!label = Err.Description
End Sub
