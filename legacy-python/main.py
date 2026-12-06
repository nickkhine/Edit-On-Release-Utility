import tkinter as tk
from tkinter import ttk
from pynput import mouse, keyboard
from playsound import playsound
import threading
import os

# Globals
left_mouse_down = False
edit_key = 'e'
listeners_running = False

sound_path = os.path.join(os.path.dirname(__file__), 'beep.mp3')

def play_sound():
    threading.Thread(target=playsound, args=(sound_path,), daemon=True).start()

def on_click(x, y, button, pressed):
    global left_mouse_down
    if button == mouse.Button.left:
        left_mouse_down = pressed

def on_press(key):
    try:
        if key.char == edit_key and left_mouse_down:
            play_sound()
    except AttributeError:
        pass  # Ignore special keys

# Start/Stop listeners
mouse_listener = None
keyboard_listener = None

def start_listeners():
    global mouse_listener, keyboard_listener, listeners_running
    if not listeners_running:
        mouse_listener = mouse.Listener(on_click=on_click)
        keyboard_listener = keyboard.Listener(on_press=on_press)
        mouse_listener.start()
        keyboard_listener.start()
        listeners_running = True
        status_label.config(text="Status: Listening", foreground="green")

def stop_listeners():
    global mouse_listener, keyboard_listener, listeners_running
    if listeners_running:
        if mouse_listener:
            mouse_listener.stop()
        if keyboard_listener:
            keyboard_listener.stop()
        listeners_running = False
        status_label.config(text="Status: Stopped", foreground="red")

# GUI
def on_key_entry_change(event):
    global edit_key
    value = key_entry.get().strip().lower()
    if value:
        edit_key = value[0]

app = tk.Tk()
app.title("Mouse + Key Sound Trigger")
app.geometry("300x200")

ttk.Label(app, text="Edit Key:").pack(pady=5)
key_entry = ttk.Entry(app)
key_entry.insert(0, edit_key)
key_entry.bind("<KeyRelease>", on_key_entry_change)
key_entry.pack()

ttk.Button(app, text="Start", command=start_listeners).pack(pady=10)
ttk.Button(app, text="Stop", command=stop_listeners).pack(pady=5)

status_label = ttk.Label(app, text="Status: Stopped", foreground="red")
status_label.pack(pady=10)

app.protocol("WM_DELETE_WINDOW", lambda: (stop_listeners(), app.destroy()))
app.mainloop()