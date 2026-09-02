using Tokimu.AssetViewer.Blazor.Sample.Components;

var builder = WebApplication.CreateBuilder(args);
// Keep the handoff host runnable without Windows Event Log registration or
// elevation. Viewer diagnostics remain available through the component console.
builder.Logging.ClearProviders();
builder.Logging.AddSimpleConsole();
builder.Services.AddRazorComponents().AddInteractiveServerComponents();

var app = builder.Build();
app.UseStaticFiles();
app.UseAntiforgery();
app.MapRazorComponents<App>().AddInteractiveServerRenderMode();
app.Run();
