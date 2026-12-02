namespace Snowball.Desktop.Services;

// The cleanup steps are independent. Failure to restore an external resource
// must not suppress the diagnostic report. No input, retries or restart here.
internal static class SessionCleanup
{
    internal static async Task RunAsync(Func<Task<string>>? restore, Action writeReport, Action<string> log)
    {
        try
        {
            if (restore is not null) log(await restore());
        }
        catch (Exception ex)
        {
            log("Could not finish clipboard restoration: " + ex.GetType().Name);
        }
        try
        {
            writeReport();
            log("Local session summary saved to reports/last-session.json (no raw logs or secrets).");
        }
        catch (Exception ex)
        {
            log("Could not save local summary: " + ex.GetType().Name);
        }
    }
}
