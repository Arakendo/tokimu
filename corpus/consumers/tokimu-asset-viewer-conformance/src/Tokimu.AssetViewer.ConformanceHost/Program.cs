using Tokimu.AssetViewer.ConformanceHost.Components;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.Logging.AddSimpleConsole(options => options.SingleLine = true);
builder.WebHost.UseStaticWebAssets();
builder.Services
    .AddRazorComponents()
    .AddInteractiveServerComponents();

var app = builder.Build();
app.UsePathBase("/tokimu-asset-viewer");
app.UseStaticFiles();
app.UseAntiforgery();
app.MapRazorComponents<App>()
    .AddInteractiveServerRenderMode();
app.Run();
