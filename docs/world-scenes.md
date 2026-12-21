# Save a time and weather scene

**Windows development build · F10 → World → My scenes**. From **Weather** at the top of World, press **Up** once. This menu stores six scenes per profile. Your character stays in place.

## Try a foggy sunrise

1. Select **Draft hour**, use Left or Right to choose **06:00**, then confirm. Choose **Fog** under **Draft weather**.
2. Open an **Empty** scene slot. Check the hour and weather, then confirm **Save draft**. The world stays unchanged.
3. Open that slot and confirm **Apply scene** to see it in free roam. To try an unsaved combination, use **Apply draft** instead.

Use **Enter / A / Cross** to select and confirm. **Esc / B / Circle** cancels a pending choice. Closing F10 also cancels it.

**Thunderstorm** and **Max thunderstorm** can produce lightning flashes. Read the warning before applying either one. Choose **Automatic weather** to stop the override while leaving the clock alone. The [weather guide](spawn.md#thunderstorms) covers wind and rain settings.

## Change a saved scene

Open a filled slot and use Left or Right to pick an action. **Edit a copy** brings the saved settings into the draft. Change the hour or weather, then select another empty slot to keep both versions. **Replace with draft** overwrites the selected slot. **Delete scene** clears only that slot. Both actions ask for confirmation.

The game sets the hour first. If it refuses the hour, the sky stays unchanged. A mission can override weather even after the game accepts the hour. The clock keeps running. Reapply the scene to return to its starting hour.

The six slots live in `ram-assist/world-scenes.txt` beside the profile’s `settings.ini`. The draft lasts for the current session. If the file is unreadable or another program changes it, Vice Visor leaves the file untouched. Check the file and restart the profile to reload it.
