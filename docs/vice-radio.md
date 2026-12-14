# Vice Radio

Give each drive its own soundtrack. Load a sunset mix into **Neon Coast**, keep the fast tracks in **After Hours**, and put your long, slow Sunday playlist in **Daybreak**. Each station has a different sleeve, its own queue and a bookmark for your current song.

## Start a session

1. Open [`tools/vice-radio.html`](../tools/vice-radio.html) from your copy of Vice Visor in a desktop browser. If you’re on GitHub, save the raw HTML file to your computer and double-click it. That single file contains the player and original artwork.
2. Pick a station. Select **Add songs** or drag local audio files onto the queue. You can add up to 250 songs per station. Try MP3 or WAV first. Other formats depend on your browser.
3. Press **Play**. Use **Cover art** to give the station a JPEG, PNG or WebP image up to 12 MB. A square picture fits best. **Reset** brings back the illustrated sleeve.
4. Leave the tab open and switch back to the game. Adjust the player’s volume to balance it with the engine and street sounds. The game’s own music volume remains separate.

Vice Radio runs in the browser alongside the game. It comes with no music and makes no changes to the game, its files or its radio wheel.

## Run your own station

| Control | What happens |
| --- | --- |
| Click a song | Play it now. File names like `Artist - Track.mp3` split into two lines. |
| Seek bar | Drag or use the arrow keys to move through a track once its length is known. |
| Previous / Next | Step through the queue, wrapping around at either end. |
| Shuffle queue | Keep the current track playing, put it first and shuffle the remaining tracks once. |
| Repeat queue | Loop the station when the last track finishes. Without repeat, playback stops there. |
| Up / Down / × | Move a song or remove it from this station. |
| Clear queue | Select twice to confirm. Press Escape to cancel. The station’s cover stays. |
| Station buttons | Pause and change queues. Come back and press Play to resume. |

Press **K** in the tab to toggle playback when a slider is not focused. Browsers that support system media controls can also handle play, pause, previous, next and seeking through your keyboard or headset. If a key goes to another app, use the player controls in the tab. If a file cannot play, skip it with **Next** or try a different format.

## Your files and privacy

The player reads only the files you choose or drop. It uses temporary browser links for playback and cover art. It does not upload, edit or delete your originals. Track titles, artist names and artwork may appear in your operating system’s media controls, including the lock screen.

**Closing or reloading the page clears all three queues, bookmarks and custom covers.** No account, internet connection, installation or saved browser library is needed.

## Check the player offline

From the repository root, run `node scripts/tests/vice-radio.cjs`. The checks run both scripts with simulated browser controls, audio and files. They cover queue limits and ordering, station changes, playback controls, media keys, cover art and temporary link cleanup. Real audio decoding and hardware media keys depend on the browser and device.
