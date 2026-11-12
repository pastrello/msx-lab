; Ultimo Sinal 0.1.0 - MSX1 cartridge, 16 KiB. Original game code.
; BIOS remains in page 0, cartridge in page 1, game RAM in page 3.
    ORG $4000
    DB "AB"
    DW boot,0,0,0,0,0,0

CHGMOD  EQU $005F
LDIRVM  EQU $005C
WRTVDP  EQU $0047
GTSTCK  EQU $00D5
GTTRIG  EQU $00D8
SNSMAT  EQU $0141
WRTPSG  EQU $0093

STATE   EQU $C001          ; 0 title, 1 playing, 2 game over, 3 completed
PLAYER_X EQU $C002
PLAYER_Y EQU $C003
ENEMY_X EQU $C004
ENEMY_Y EQU $C005
SHOT_X  EQU $C006
SHOT_Y  EQU $C007          ; 255 means inactive
BOMB_X  EQU $C008
BOMB_Y  EQU $C009
FRAME   EQU $C00A
SCROLL  EQU $C00B
MAPROW  EQU $C00C
LIVES   EQU $C00D
SCORE   EQU $C00E          ; packed BCD, one point per destroyed object
INVULN  EQU $C00F
TARGET_Y EQU $C010         ; target X = 176
TICKS   EQU $C011          ; 16-bit elapsed game frames
FIRE_A  EQU $C013
FIRE_B  EQU $C014
PREVIOUS_FIRE EQU $C015
SOUND_TIME EQU $C016
DIRECTION EQU $C017
NAMES   EQU $C100
SAT     EQU $C400

boot:
    di
    ld sp,$F000
    ld hl,$C000
    ld de,$C001
    ld bc,$417
    xor a
    ld (hl),a
    ldir
    ld a,$A5
    ld ($C000),a           ; diagnostic marker used by integration checks
    ei
    ld a,2
    call CHGMOD
    ld a,15
    ld ($F3E9),a          ; foreground
    ld a,1
    ld ($F3EA),a          ; background
    ld ($F3EB),a          ; border
    ld b,1
    ld c,7
    call WRTVDP
    ld a,($F3E0)
    or 2
    and $FE
    ld b,a
    ld c,1
    call WRTVDP           ; 16x16 sprites, no magnification
    ld hl,patterns
    ld de,0
    ld bc,2048
    call LDIRVM
    ld hl,patterns
    ld de,$0800
    ld bc,2048
    call LDIRVM
    ld hl,patterns
    ld de,$1000
    ld bc,2048
    call LDIRVM
    ld hl,colors
    ld de,$2000
    ld bc,2048
    call LDIRVM
    ld hl,colors
    ld de,$2800
    ld bc,2048
    call LDIRVM
    ld hl,colors
    ld de,$3000
    ld bc,2048
    call LDIRVM
    ld hl,sprites
    ld de,$3800
    ld bc,128
    call LDIRVM
    call silence
    call title
main:
    halt                  ; BIOS VBlank interrupt also scans the keyboard
    ld hl,FRAME
    inc (hl)
    call inputs
    ld a,(STATE)
    cp 1
    jp z,play_frame
    ld a,(FIRE_A)
    ld b,a
    ld a,(PREVIOUS_FIRE)
    cpl
    and b
    push af
    ld a,b
    ld (PREVIOUS_FIRE),a
    pop af
    jp z,main
    call new_game
    jp main

inputs:
    ld a,1
    call GTSTCK
    or a
    jr nz,.direction
    xor a
    call GTSTCK
.direction:
    ld (DIRECTION),a
    ld a,1
    call GTTRIG
    ld (FIRE_A),a
    xor a
    call GTTRIG
    ld b,a
    ld a,(FIRE_A)
    or b
    ld (FIRE_A),a
    ld a,3
    call GTTRIG
    ld (FIRE_B),a
    ld a,5
    call SNSMAT
    ld b,a
    bit 7,b               ; Z
    jr nz,.x
    ld a,255
    ld (FIRE_A),a
.x:
    bit 5,b               ; X
    ret nz
    ld a,255
    ld (FIRE_B),a
    ret

new_game:
    ld a,1
    ld (STATE),a
    ld a,120
    ld (PLAYER_X),a
    ld a,140
    ld (PLAYER_Y),a
    ld a,3
    ld (LIVES),a
    xor a
    ld (SCORE),a
    ld (MAPROW),a
    ld (SCROLL),a
    ld (TICKS),a
    ld (TICKS+1),a
    ld (INVULN),a
    ld a,255
    ld (SHOT_Y),a
    ld (BOMB_Y),a
    ld (TARGET_Y),a
    call clear_names
    ld b,22
.fill:
    push bc
    call scroll_row
    pop bc
    djnz .fill
    call spawn_enemy
    call hud
    call render
    ret

play_frame:
    ld hl,TICKS
    inc (hl)
    jr nz,.time
    inc hl
    inc (hl)
.time:
    ld hl,(TICKS)
    ld de,1800
    or a
    sbc hl,de
    jp nc,won
    call move_player
    ld hl,SCROLL
    inc (hl)
    ld a,(hl)
    and 7
    call z,scroll_row
    call update_shot
    call update_bomb
    call update_enemy
    ld a,(STATE)
    cp 1
    jp nz,main
    call update_sound
    call hud
    call render
    jp main

move_player:
    ld a,(DIRECTION)
    cp 9
    ret nc
    add a,a
    ld e,a
    ld d,0
    ld hl,directions
    add hl,de
    ld a,(PLAYER_X)
    add a,(hl)
    cp 4
    jr nc,.right
    ld a,4
.right:
    cp 237
    jr c,.store_x
    ld a,236
.store_x:
    ld (PLAYER_X),a
    inc hl
    ld a,(PLAYER_Y)
    add a,(hl)
    cp 8
    jr nc,.bottom
    ld a,8
.bottom:
    cp 149
    jr c,.store_y
    ld a,148
.store_y:
    ld (PLAYER_Y),a
    ret
directions:
    db 0,0, 0,-2, 2,-2, 2,0, 2,2, 0,2, -2,2, -2,0, -2,-2

update_shot:
    ld a,(SHOT_Y)
    cp 255
    jr nz,.move
    ld a,(FIRE_A)
    or a
    ret z
    ld a,(PLAYER_X)
    ld (SHOT_X),a
    ld a,(PLAYER_Y)
    ld (SHOT_Y),a
    ld e,70
    call effect
    ret
.move:
    sub 5
    jr c,.off
    ld (SHOT_Y),a
    ld b,a
    ld a,(ENEMY_Y)
    sub b
    add a,10
    cp 21
    ret nc
    ld a,(SHOT_X)
    ld b,a
    ld a,(ENEMY_X)
    sub b
    add a,10
    cp 21
    ret nc
    call add_score
    call spawn_enemy
    ld e,170
    call effect
.off:
    ld a,255
    ld (SHOT_Y),a
    ret

update_bomb:
    ld a,(BOMB_Y)
    cp 255
    jr nz,.move
    ld a,(FIRE_B)
    or a
    ret z
    ld a,(PLAYER_X)
    ld (BOMB_X),a
    ld a,(PLAYER_Y)
    ld (BOMB_Y),a
    ret
.move:
    sub 3
    jr c,.off
    ld (BOMB_Y),a
    ld b,a
    ld a,(TARGET_Y)
    cp 255
    ret z
    sub b
    add a,10
    cp 21
    ret nc
    ld a,(BOMB_X)
    sub 176
    add a,10
    cp 21
    ret nc
    call target_pointer
    ld a,11               ; crater remains on the map
    ld (hl),a
    inc hl
    ld (hl),a
    ld de,31
    add hl,de
    ld (hl),a
    inc hl
    ld (hl),a
    ld a,255
    ld (TARGET_Y),a
    call add_score
    ld e,220
    call effect
.off:
    ld a,255
    ld (BOMB_Y),a
    ret

update_enemy:
    ld hl,ENEMY_Y
    inc (hl)
    ld a,(hl)
    cp 164
    call nc,spawn_enemy
    ld a,(FRAME)
    and 1
    jr nz,.collision
    ld a,(FRAME)
    and 32
    ld hl,ENEMY_X
    jr z,.left
    inc (hl)
    jr .collision
.left:
    dec (hl)
.collision:
    ld hl,INVULN
    ld a,(hl)
    or a
    jr z,.test
    dec (hl)
    ret
.test:
    ld a,(PLAYER_Y)
    ld b,a
    ld a,(ENEMY_Y)
    sub b
    add a,12
    cp 25
    ret nc
    ld a,(PLAYER_X)
    ld b,a
    ld a,(ENEMY_X)
    sub b
    add a,12
    cp 25
    ret nc
    ld hl,LIVES
    dec (hl)
    jp z,lost
    ld a,90
    ld (INVULN),a
    ld e,250
    call effect
    jp spawn_enemy

spawn_enemy:
    ld a,(FRAME)
    ld b,a
    ld a,(MAPROW)
    add a,b
    and 127
    add a,40
    ld (ENEMY_X),a
    xor a
    ld (ENEMY_Y),a
    ret
add_score:
    ld a,(SCORE)
    cp $99
    ret z
    add a,1
    daa
    ld (SCORE),a
    ret

; Shift only the 22 playfield rows. Two HUD rows stay fixed.
scroll_row:
    ld hl,NAMES+671
    ld de,NAMES+703
    ld bc,672
    lddr
    ld hl,MAPROW
    inc (hl)
    ld a,(hl)
    and 63
    ld l,a
    ld h,0
    add hl,hl
    add hl,hl
    add hl,hl
    add hl,hl
    add hl,hl
    ld de,coast_map
    add hl,de
    ld de,NAMES
    ld bc,32
    ldir
    ld a,(TARGET_Y)
    cp 255
    jr z,.spawn
    add a,8
    cp 160
    jr c,.draw
    ld a,255
    ld (TARGET_Y),a
    ret
.spawn:
    ld a,(MAPROW)
    and 31
    ret nz
    xor a
.draw:
    ld (TARGET_Y),a
    call target_pointer
    ld (hl),12
    inc hl
    ld (hl),13
    ld de,31
    add hl,de
    ld (hl),14
    inc hl
    ld (hl),15
    ret
target_pointer:
    ld a,(TARGET_Y)
    and $F8
    ld l,a
    ld h,0
    add hl,hl
    add hl,hl
    ld de,NAMES+22
    add hl,de
    ret

hud:
    ld hl,hud_text
    ld de,NAMES+704
    call text
    ld a,(LIVES)
    add a,'0'
    ld (NAMES+710),a
    ld a,(SCORE)
    rrca
    rrca
    rrca
    rrca
    and 15
    add a,'0'
    ld (NAMES+721),a
    ld a,(SCORE)
    and 15
    add a,'0'
    ld (NAMES+722),a
    ld hl,controls_text
    ld de,NAMES+736
    jp text

render:
    ld a,(PLAYER_Y)
    dec a
    ld (SAT),a
    ld a,(PLAYER_X)
    ld (SAT+1),a
    xor a
    ld (SAT+2),a
    ld a,(INVULN)
    and 4
    ld a,15
    jr z,.player_color
    xor a
.player_color:
    ld (SAT+3),a
    ld a,(ENEMY_Y)
    dec a
    ld (SAT+4),a
    ld a,(ENEMY_X)
    ld (SAT+5),a
    ld a,4
    ld (SAT+6),a
    ld a,8
    ld (SAT+7),a
    ld a,(SHOT_Y)
    call sprite_y
    ld (SAT+8),a
    ld a,(SHOT_X)
    ld (SAT+9),a
    ld a,8
    ld (SAT+10),a
    ld a,10
    ld (SAT+11),a
    ld a,(BOMB_Y)
    call sprite_y
    ld (SAT+12),a
    ld a,(BOMB_X)
    ld (SAT+13),a
    ld a,12
    ld (SAT+14),a
    ld a,7
    ld (SAT+15),a
    ld a,208
    ld (SAT+16),a
    ld hl,SAT
    ld de,$1B00
    ld bc,17
    call LDIRVM
upload_names:
    ld hl,NAMES
    ld de,$1800
    ld bc,768
    jp LDIRVM
sprite_y:
    cp 255
    jr z,.hidden
    dec a
    ret
.hidden:
    ld a,200
    ret
clear_names:
    ld hl,NAMES
    ld de,NAMES+1
    ld bc,767
    ld (hl),32
    ldir
    ret
text:
    ld a,(hl)
    or a
    ret z
    ld (de),a
    inc de
    inc hl
    jr text

title:
    call clear_names
    ld hl,title_text
    ld de,NAMES+32*5+10
    call text
    ld hl,subtitle
    ld de,NAMES+32*8+7
    call text
    ld hl,mission_text
    ld de,NAMES+32*11+3
    call text
    ld hl,start_text
    ld de,NAMES+32*15+6
    call text
    ld hl,controls_text
    ld de,NAMES+32*18
    call text
    jp hide_and_upload
lost:
    ld a,2
    ld (STATE),a
    ld hl,lost_text
    jr end_screen
won:
    ld a,3
    ld (STATE),a
    ld hl,won_text
    call end_screen
    jp main
end_screen:
    push hl
    call clear_names
    pop hl
    ld de,NAMES+32*8+7
    call text
    ld hl,start_text
    ld de,NAMES+32*13+6
    call text
    ld a,(FIRE_A)
    ld (PREVIOUS_FIRE),a
    call silence
hide_and_upload:
    ld a,208
    ld (SAT),a
    ld hl,SAT
    ld de,$1B00
    ld bc,1
    call LDIRVM
    jp upload_names

effect:                    ; brief PSG tone, E = period
    xor a
    call WRTPSG
    ld a,1
    ld e,1
    call WRTPSG
    ld a,8
    ld e,12
    call WRTPSG
    ld a,5
    ld (SOUND_TIME),a
    ret
update_sound:
    ld hl,SOUND_TIME
    ld a,(hl)
    or a
    ret z
    dec (hl)
    ret nz
    ld a,8
    ld e,0
    jp WRTPSG
silence:
    ld a,7
    ld e,$BE              ; keep PSG I/O directions as required for joystick
    call WRTPSG
    ld a,8
    ld e,0
    call WRTPSG
    ld a,9
    ld e,0
    call WRTPSG
    ld a,10
    ld e,0
    jp WRTPSG

title_text: db "ULTIMO SINAL",0
subtitle: db "COSTA DA COLONIA",0
mission_text: db "INVESTIGUE O TRANSMISSOR",0
start_text: db "APERTE A OU ESPACO",0
controls_text: db " A/Z TIRO   B/X BOMBA   SETAS",0
hud_text: db "VIDAS 0   PONTOS  00   COSTA",0
lost_text: db "CONTATO PERDIDO",0
won_text: db "SINAL LOCALIZADO",0

    INCLUDE "../assets/graphics.asm"
    ASSERT $ <= $8000
    DS $8000-$,$FF

