' 配列の見本 / sample: arrays
Sub SumParts()
    Dim a(1 To 3) As Double
    Dim names(2) As String
    Dim i As Integer, s As Double
    a(1) = rs!price
    a(2) = rs!qty
    a(3) = a(1) * a(2)
    For i = LBound(a) To UBound(a)
        s = s + a(i)
    Next i
    names(0) = "x"
    names(2) = UCase(rs!name)
    Debug.Print "n=" & (UBound(a) - LBound(a) + 1)
    Debug.Print "sum=" & s
    rs!total = s
    rs!tax = UBound(a) - LBound(a) + 1
    rs!label = names(0) & names(1) & names(2)
End Sub
