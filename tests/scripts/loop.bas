' Exit For / Exit Do の見本 / sample: leaving loops
Sub Main()
    Dim i As Integer, n As Integer, s As String
    For i = 1 To 10
        If i > 3 Then
            Exit For
        End If
        s = s & i
    Next i
    Debug.Print "for=" & s & " i=" & i
    n = 0
    Do While True
        n = n + 1
        If n >= 5 Then
            Exit Do
        End If
    Loop
    Debug.Print "do=" & n
    rs!label = s
    rs!total = n
    rs!tax = i
End Sub
