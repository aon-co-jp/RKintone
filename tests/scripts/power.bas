' ^ と Sgn の見本 / sample: ^ and Sgn
Sub Main()
    Debug.Print (2 ^ 10) & " " & (2 ^ -1) & " " & (-2 ^ 2) & " " & (2 ^ 3 ^ 2)
    Debug.Print Sgn(-5) & " " & Sgn(0) & " " & Sgn(3.2)
    rs!total = rs!price * 2 ^ 2
    rs!tax = Sgn(rs!qty - 10)
End Sub
