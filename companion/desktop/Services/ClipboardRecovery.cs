namespace Snowball.Desktop.Services;

internal enum RestoreResult { Restored, Changed, Busy, Failed }

internal static class ClipboardRecovery
{
    // Bounded retry only for a pre-write busy clipboard. The caller must
    // verify sequence and payload on every attempt. No disk backup.
    internal static async Task<RestoreResult> RunAsync(Func<RestoreResult> attempt, Func<Task>? delay = null)
    {
        for (int i = 0; i < 3; i++)
        {
            var result = attempt();
            if (result != RestoreResult.Busy || i == 2) return result;
            if (delay is null) await Task.Delay(100);
            else await delay();
        }
        return RestoreResult.Failed;
    }

    internal static string Message(RestoreResult result) => result switch
    {
        RestoreResult.Restored => "Previous clipboard restored.",
        RestoreResult.Changed => "Clipboard changed; current contents preserved.",
        RestoreResult.Busy => "Clipboard was busy; previous contents could not be restored.",
        _ => "Clipboard could not be restored safely; no further writes attempted."
    };
}
