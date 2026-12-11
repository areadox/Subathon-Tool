using System;

// Streamer.bot – Action "Subathon Bus"
// Leitet Nachrichten zwischen Subathon-Overlay und Subathon-Dock weiter.
// Overlay und Dock rufen diese Action per WebSocket auf (DoAction) und
// übergeben ein Argument "payload" (JSON-Text). Die Action schickt es an
// alle verbundenen WebSocket-Clients weiter.
public class CPHInline
{
    public bool Execute()
    {
        if (!CPH.TryGetArg("payload", out string payload) || string.IsNullOrWhiteSpace(payload))
            return false;

        CPH.WebsocketBroadcastJson(payload);
        return true;
    }
}
