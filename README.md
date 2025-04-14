# 🎮 Mouse + Key Sound Trigger for Fortnite Edit Training

This simple Python application plays a sound whenever the user presses a specific key **while holding down the left mouse button**. It’s designed as a training tool for Fortnite players using **edit on release**, providing an **audio cue** when a player:

- Attempts to confirm an edit with their edit key bind
- Tries to start an edit while still holding a build

This feedback helps identify and correct timing mistakes during gameplay.

---

## 💡 Features

- ✅ **Customizable Key Bind**: Choose your own key for triggering the sound.
- 🎧 **Instant Audio Feedback**: Get a sound cue every time the condition is met.
- 🖱️ **Mouse + Keyboard Listener**: Only triggers when a key is pressed **with** the left mouse button held.
- 🖥️ **Simple GUI**: Start/Stop the listener and set your key all from an easy interface.

---

## 🚀 Getting Started

### Prerequisites

Make sure you have the following Python packages installed:

```bash
pip install pynput playsound
```

---

## 🕹️ How It Works

This tool is designed to give audio feedback when specific actions occur during gameplay, particularly useful for players who use **edit on release** in Fortnite.

### ✅ Steps to Use:

1. **Launch the App**  
   Run the script and the GUI window will open.

2. **Set Your Edit Key**  
   In the text field labeled `Edit Key`, enter the key you use for editing in Fortnite (e.g., `e`).

3. **Press Start**  
   Click the **Start** button to begin listening for inputs.

4. **Triggering the Sound**  
   Once active, the program will play a sound when **both** of the following happen:
   - You press the **edit key** you configured
   - While holding down the **left mouse button**



