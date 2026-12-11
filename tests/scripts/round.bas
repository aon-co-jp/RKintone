' Round(偶数丸め)・Mod・\ の見本 / sample: Round (banker's), Mod, integer division
Sub Main()
    Dim x As Double
    Debug.Print Round(2.5) & " " & Round(3.5) & " " & Round(-2.5) & " " & Round(1.125, 2)
    Debug.Print (10 Mod 3) & " " & (-7 Mod 3) & " " & (5.5 Mod 2) & " " & (7.4 Mod 2)
    Debug.Print (7 \ 2) & " " & (-7 \ 2) & " " & (7.5 \ 2)
    On Error Resume Next
    x = 1 Mod 0
    Debug.Print "err=" & Err.Number
    rs!total = rs!price \ 7
End Sub
