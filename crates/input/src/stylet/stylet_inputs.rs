use crate::stylet::stylet_manager::{
    AxisEventState, ButtonEventState, MyLibInputEvent, PhaseZoomEventState, ProximityEventState,
    StyletEvent, TipEventState, TouchpadAxisEventState, TouchpadMoveEventState,
    TouchpadZoomEventState,
};
use std::fs::OpenOptions;
use std::os::unix::{
    fs::OpenOptionsExt,
    io::{AsRawFd, OwnedFd},
};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;

use eframe::egui::{self};
use fastnote_state::state::WindowState;
use input::event::gesture::{GestureEventCoordinates, GesturePinchEventTrait};
use input::event::pointer::PointerScrollEvent;
use input::event::tablet_tool::TabletToolType;
use input::event::PointerEvent;
use input::{
    event::{
        tablet_tool::{TabletToolEvent, TabletToolEventTrait},
        Event,
    },
    Libinput, LibinputInterface,
};

struct Interface;

impl LibinputInterface for Interface {
    fn open_restricted(&mut self, path: &Path, flags: i32) -> Result<OwnedFd, i32> {
        OpenOptions::new()
            .custom_flags(flags)
            .read(true)
            .write(true)
            .open(path)
            //.map(|f| unsafe { OwnedFd::from_raw_fd(f.into_raw_fd()) })
            .map(OwnedFd::from)
            .map_err(|e| e.raw_os_error().unwrap_or(-1))
    }

    fn close_restricted(&mut self, fd: OwnedFd) {
        drop(fd);
    }
}

// --- Interface libinput ---
#[allow(unsafe_code)]
// pub fn spawn_pen_thread(stack: Arc<Mutex<Vec<TabletToolEvent>>>, window_state: Arc<Mutex<WindowState>>) {
pub fn spawn_pen_thread(
    window_state: Arc<Mutex<WindowState>>,
    events: Arc<Mutex<Vec<MyLibInputEvent>>>,
    width: u32,
    height: u32,
    ctx: egui::Context,
) {
    thread::spawn(move || {
        let mut input = Libinput::new_with_udev(Interface);
        input.udev_assign_seat("seat0").unwrap();

        let fd = input.as_raw_fd();

        loop {
            let mut pollfd = libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
            unsafe { libc::poll(&mut pollfd, 1, -1) };

            input.dispatch().unwrap();

            std::thread::sleep(std::time::Duration::from_millis(3));
            let window_pos = window_state.lock().unwrap().pos.clone();
            let mut batch: Vec<MyLibInputEvent> = vec![];
            for event in &mut input {
                match event {
                    Event::Tablet(tablet_event) => {
                        // if !matches!(tablet_event, TabletToolEvent::Axis(_)){
                        //     println!("tablet_event: {tablet_event:?}");

                        // }
                        // println!("{:?}", tablet_event.tool().tool_type());
                        let pos = egui::pos2(
                            tablet_event.x_transformed(width) as f32 - window_pos.x,
                            tablet_event.y_transformed(height) as f32 - window_pos.y, //todo ppp
                        );
                        let tooltype = tablet_event.tool().tool_type().unwrap_or_else(|| {
                            println!("No tool type, default: pen");
                            TabletToolType::Pen
                        });
                        match tablet_event {
                            TabletToolEvent::Axis(axis_event) => {
                                batch.push(MyLibInputEvent::Stylet(StyletEvent::Axis(
                                    AxisEventState::new(
                                        pos,
                                        axis_event.pressure(),
                                        axis_event.distance(),
                                        axis_event.tilt_x(),
                                        axis_event.tilt_y(),
                                        tooltype,
                                    ),
                                )));
                            }
                            TabletToolEvent::Tip(tip_event) => {
                                batch.push(MyLibInputEvent::Stylet(StyletEvent::Tip(
                                    TipEventState::new(
                                        pos,
                                        tip_event.pressure(),
                                        tip_event.distance(),
                                        tip_event.tilt_x(),
                                        tip_event.tilt_y(),
                                        tip_event.tip_state(),
                                        tooltype,
                                    ),
                                )));
                            }
                            TabletToolEvent::Proximity(proximity_event) => {
                                batch.push(MyLibInputEvent::Stylet(StyletEvent::Proximity(
                                    ProximityEventState::new(
                                        pos,
                                        proximity_event.pressure(),
                                        proximity_event.distance(),
                                        proximity_event.tilt_x(),
                                        proximity_event.tilt_y(),
                                        proximity_event.proximity_state(),
                                        tooltype,
                                    ),
                                )));
                            }
                            TabletToolEvent::Button(button_event) => {
                                batch.push(MyLibInputEvent::Stylet(StyletEvent::Button(
                                    ButtonEventState::new(
                                        button_event.button(),
                                        button_event.button_state(),
                                        tooltype,
                                    ),
                                )));
                            }
                            _ => todo!(),
                        }
                    }
                    // Event::Touch(tablet_pad_event) => {

                    // }
                    //
                    Event::Gesture(gesture) => match gesture {
                        input::event::GestureEvent::Pinch(pinch) => match pinch {
                            input::event::gesture::GesturePinchEvent::Begin(_begin) => {
                                batch.push(MyLibInputEvent::Touchpad(
                                    crate::stylet::stylet_manager::TouchpadEvent::Zoom(
                                        TouchpadZoomEventState::new(
                                            PhaseZoomEventState::BEGIN,
                                            0.,
                                            0.,
                                            1.,
                                        ),
                                    ),
                                ));
                            }
                            input::event::gesture::GesturePinchEvent::End(end) => {
                                batch.push(MyLibInputEvent::Touchpad(
                                    crate::stylet::stylet_manager::TouchpadEvent::Zoom(
                                        TouchpadZoomEventState::new(
                                            PhaseZoomEventState::END,
                                            0.,
                                            0.,
                                            end.scale(),
                                        ),
                                    ),
                                ));
                            }
                            input::event::gesture::GesturePinchEvent::Update(update) => {
                                // update.dx();
                                // update.dy();
                                #[cfg(feature = "debug-input")]
                                // println!("gesture pinch update: {:?}", update.dx());
                                // println!("gesture pinch update: {:?}", update.dy());
                                println!("gesture pinch update scale {:?}", update.scale());
                                batch.push(MyLibInputEvent::Touchpad(
                                    crate::stylet::stylet_manager::TouchpadEvent::Zoom(
                                        TouchpadZoomEventState::new(
                                            PhaseZoomEventState::UPDATE,
                                            update.dx(),
                                            update.dy(),
                                            update.scale(),
                                        ),
                                    ),
                                ));
                            }
                            _ => {
                                #[cfg(feature = "debug-input")]
                                println!("gesture pinch: {:?}", pinch);
                            }
                        },
                        _ => {
                            #[cfg(feature = "debug-input")]
                            println!("Gesture: {:?}", gesture);
                        }
                    },
                    // Hmm, button encoding can be found on:
                    // https://github.com/torvalds/linux/blob/master/include/uapi/linux/input-event-codes.h
                    // Value are hexa: 272=0x110
                    //
                    Event::Pointer(pointer) => match pointer {
                        PointerEvent::Button(event) => {
                            println!("pointer button event : {:?}", event);
                            println!("click: {:?}", event.button());
                            println!("click state: {:?}", event.button_state());
                            if event.button() == 272 {
                                println!("Left button");
                            }
                            if event.button() == 273 {
                                println!("Right button");
                            }
                        }
                        PointerEvent::Motion(pointer_motion_event) => {
                            batch.push(MyLibInputEvent::Touchpad(
                                crate::stylet::stylet_manager::TouchpadEvent::Move(
                                    TouchpadMoveEventState::new(
                                        pointer_motion_event.dx(),
                                        pointer_motion_event.dy(),
                                    ),
                                ),
                            ));
                        }
                        PointerEvent::ScrollFinger(pointer_scroll_event) => {
                            #[cfg(feature = "debug-input")]
                            println!("tt: {:?}", pointer_scroll_event);
                            if pointer_scroll_event.has_axis(input::event::pointer::Axis::Vertical)
                            {
                                let dx = pointer_scroll_event
                                    .scroll_value(input::event::pointer::Axis::Vertical);
                                #[cfg(feature = "debug-input")]
                                println!("dx: {:?}", dx);
                                batch.push(MyLibInputEvent::Touchpad(
                                    crate::stylet::stylet_manager::TouchpadEvent::Axis(
                                        TouchpadAxisEventState::new(dx, 0.),
                                    ),
                                ));
                            }
                            if pointer_scroll_event
                                .has_axis(input::event::pointer::Axis::Horizontal)
                            {
                                let dy = pointer_scroll_event
                                    .scroll_value(input::event::pointer::Axis::Horizontal);
                                #[cfg(feature = "debug-input")]
                                println!("dy: {:?}", dy);
                                batch.push(MyLibInputEvent::Touchpad(
                                    crate::stylet::stylet_manager::TouchpadEvent::Axis(
                                        TouchpadAxisEventState::new(0., dy),
                                    ),
                                ));
                            }
                            // let dy = pointer_scroll_event.scroll_value(Axis::Vertical);
                            // batch.push(MyLibInputEvent::Touchpad(
                            //     crate::stylet::stylet_manager::TouchpadEvent::Move(
                            //         MoveEventState::new(dx, dy),
                            //     ),
                            // ));
                        }
                        _ => {
                            #[cfg(feature = "debug-input")]
                            println!("Scroll finger: {:?}", pointer);
                        }
                    },
                    _ => {
                        #[cfg(feature = "debug-input")]
                        println!("Pointer: {:?}", event)
                    }
                }

                //attention, bouton erase considéré à part
            }
            let must_repaint = !batch.is_empty();
            events.lock().unwrap().extend(batch);
            if must_repaint {
                ctx.request_repaint_after_secs(0.1);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            // println!("append");
            // println!("append");
            // println!("append");
            // println!("append");
        }
    });
}
