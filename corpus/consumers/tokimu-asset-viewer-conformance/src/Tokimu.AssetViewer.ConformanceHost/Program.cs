using Tokimu.AssetViewer.ConformanceHost.Components;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.ClearProviders();
builder.Logging.AddSimpleConsole(options => options.SingleLine = true);
builder.WebHost.UseStaticWebAssets();
builder.Services
    .AddRazorComponents()
    .AddInteractiveServerComponents();
builder.Services.AddSingleton<AssetThumbnailCache>();

var app = builder.Build();
app.UsePathBase("/tokimu-asset-viewer");
app.UseStaticFiles();
app.UseAntiforgery();
app.MapRazorComponents<App>()
    .AddInteractiveServerRenderMode();
app.MapGet("/thumbnails/{applicationRecordId}.png", (
    string applicationRecordId,
    AssetThumbnailCache cache) =>
    cache.TryGet(applicationRecordId, out var thumbnail) && thumbnail is not null
        ? Results.File(thumbnail.Bytes, thumbnail.MediaType)
        : Results.NotFound());
app.Run();
