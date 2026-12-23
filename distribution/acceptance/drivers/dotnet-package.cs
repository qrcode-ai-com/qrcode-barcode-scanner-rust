// Destination acceptance, .NET package: scan one image with the three profiles through the
// installed package and write one JSON report per profile, for
// `scripts/destination-acceptance.py reports` to judge.
//
//   dotnet run -- IMAGE OUT_DIR EDGES_DIR
//
// It is the Program.cs of a new console project that added the package. Each report is the text the
// engine returned, unchanged. EDGES_DIR is the folder `stage --edges` wrote: blank.json and
// not-an-image.json say how the package answers the two edge inputs, with the report or with
// {"refused": "the message"}. This program judges nothing.
using System.Text.Json;
using QRCodeAI.QRCodeBarcodeScanner;

if (args.Length != 3)
{
    Console.Error.WriteLine("usage: dotnet run -- IMAGE OUT_DIR EDGES_DIR");
    return 2;
}
var (image, output, edges) = (args[0], args[1], args[2]);
Directory.CreateDirectory(output);
foreach (var (name, profile) in new[] { ("fast", ScanProfile.Fast), ("frame", ScanProfile.Frame), ("full", ScanProfile.Full) })
{
    var report = Scanner.Scan(File.ReadAllBytes(image), new ScanOptions { Profile = profile, BudgetMs = 0 });
    File.WriteAllText(Path.Combine(output, name + ".json"), report.Json);
    Console.WriteLine($"{name} {string.Join(" ", report.Detections.Select(found => found.Symbology + ":" + found.Text))}");
}
foreach (var name in new[] { "blank", "not-an-image" })
{
    string answer;
    try
    {
        var bytes = File.ReadAllBytes(Path.Combine(edges, name + ".png"));
        answer = Scanner.Scan(bytes, new ScanOptions { Profile = ScanProfile.Full, BudgetMs = 0 }).Json;
    }
    catch (ScanException error)
    {
        answer = JsonSerializer.Serialize(new { refused = $"{error.Code} {error.Message}" });
    }
    File.WriteAllText(Path.Combine(output, name + ".json"), answer);
    Console.WriteLine($"{name} {answer[..Math.Min(answer.Length, 100)]}");
}
return 0;
