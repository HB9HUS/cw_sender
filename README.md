# CW Sender
This tool permits to send CW to a Ham Radio TRX via serial interface.

## command line
Once started cw_sender has the follwing behaviour.
 * Any text entered is converted to CW and sent to the TRX
 * if a macro matches (e.g. 1), it is expanded before sending
 * variables (delimited with {}) are substituted
 * when typing @10 the speed is set to 10
 * following a word, variable or counter with @25 sets the speed for this word to 25 (e.g. 5NN@60)
 * counters can be defined with #NAME, each counter starts at one and increases by 1

## config file
The config file cw_sender.yml is written in YAML.

   wpm: 25
   port: /dev/ttyUSB1
   variables:
     CALLSIGN: HB9HUS
   macros:
     1: "{CALLSIGN}"
     2: CQ CQ DE {CALLSIGN} K
     3: "R 5NN@40  #CONTEST"
     4: QRL?
   
