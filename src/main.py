from pynput import mouse, keyboard
from playsound import playsound
import threading
import os

left_mouse_down = False


sound_path = os.path.join(os.path.dirname(__file__), 'beep.mp3')

def play_sound():
    threading.Thread(target=playsound, args=(sound_path,), daemon=True).start()

def on_click(x, y, button, pressed):
    global left_mouse_down
    if button == mouse.Button.left:
        left_mouse_down = pressed

def on_press(key):
    if key == keyboard.KeyCode.from_char('e') and left_mouse_down:
        play_sound()

# Set up the listeners
mouse_listener = mouse.Listener(on_click=on_click)
keyboard_listener = keyboard.Listener(on_press=on_press)

mouse_listener.start()
keyboard_listener.start()

mouse_listener.join()
keyboard_listener.join()