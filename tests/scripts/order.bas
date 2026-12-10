Option Compare Database
' 受注の合計を計算する見本 / sample: compute an order total
Function Tax(ByVal amount As Double) As Double
    Tax = Int(amount * 0.1)
End Function

Sub CalcTotal()
    Dim subtotal As Double, i As Integer
    subtotal = rs!price * rs!qty
    If subtotal >= 10000 Then
        subtotal = subtotal - 500
        Debug.Print "discount applied"
    ElseIf subtotal = 0 Then
        MsgBox "empty order"
    Else
        Debug.Print "no discount"
    End If
    rs.Edit
    rs!tax = Tax(subtotal)
    rs!total = subtotal + Tax(subtotal)
    Dim label As String
    label = ""
    For i = 1 To 3
        label = label & i & ";"
    Next i
    rs("label") = UCase(rs!name) & "-" & label
    rs.Update
    Debug.Print "total=" & rs!total
End Sub
