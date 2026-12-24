fill 134 63 48 152 63 64 minecraft:grass_block
fill 138 64 52 148 68 60 minecraft:oak_planks hollow
fill 138 63 52 148 63 60 minecraft:stone_bricks
fill 137 69 51 149 69 51 minecraft:oak_stairs[facing=south]
fill 137 69 61 149 69 61 minecraft:oak_stairs[facing=north]
setblock 143 64 52 minecraft:oak_door[half=lower,facing=south] strict
setblock 143 65 52 minecraft:oak_door[half=upper,facing=south] strict
fill 140 65 52 141 66 52 minecraft:glass_pane
fill 145 65 52 146 66 52 minecraft:glass_pane
setblock 139 64 59 minecraft:chest[facing=north]{Items:[{Slot:0b,id:"minecraft:iron_sword",count:1,components:{"minecraft:custom_name":"Testklinge","minecraft:enchantments":{"minecraft:sharpness":2}}},{Slot:13b,id:"minecraft:bread",count:5}]} strict
setblock 140 64 59 minecraft:barrel{CustomName:"Vorrat",Items:[{Slot:3b,id:"minecraft:apple",count:12}]} strict
setblock 141 64 59 minecraft:blue_shulker_box{Items:[{Slot:1b,id:"minecraft:chest",count:1,components:{"minecraft:container":[{slot:4,item:{id:"minecraft:emerald",count:7}}]}}]} strict
setblock 142 64 59 minecraft:lectern[facing=north,has_book=true]{Book:{id:"minecraft:written_book",count:1,components:{"minecraft:written_book_content":{title:"Notiz",author:"Test",pages:["Seite eins","Seite zwei"]}}},Page:1} strict
setblock 143 64 59 minecraft:jukebox[has_record=true]{RecordItem:{id:"minecraft:music_disc_cat",count:1}} strict
setblock 144 64 59 minecraft:furnace[facing=north]{Items:[{Slot:0b,id:"minecraft:raw_iron",count:3}]} strict
setblock 145 64 59 minecraft:decorated_pot{sherds:["minecraft:angler_pottery_sherd","minecraft:brick","minecraft:heart_pottery_sherd","minecraft:brick"]} strict
setblock 146 64 59 minecraft:chiseled_bookshelf[facing=north,slot_0_occupied=true]{Items:[{Slot:0b,id:"minecraft:book",count:1}],last_interacted_slot:0} strict
setblock 147 64 59 minecraft:spawner{SpawnData:{entity:{id:"minecraft:zombie"}},Delay:200s} strict
setblock 139 66 53 minecraft:oak_wall_sign[facing=south]{front_text:{messages:["Zeile 1",{text:"Zeile 2",color:"red",bold:true},"",""],color:"blue",has_glowing_text:1b},is_waxed:1b} strict
setblock 147 64 54 minecraft:white_banner[rotation=4]{patterns:[{pattern:"minecraft:creeper",color:"green"},{pattern:"minecraft:border",color:"black"}]} strict
setblock 147 64 55 minecraft:player_head[rotation=3]{profile:{name:"Test"}} strict
setblock 147 64 56 minecraft:command_block{Command:"say hallo"} strict
setblock 147 64 57 minecraft:beehive[facing=west,honey_level=3] strict
setblock 136 64 50 minecraft:oak_sign[rotation=7]{back_text:{messages:["Rückseite äöü ß","","",""]}} strict
fill 150 63 50 151 63 62 minecraft:water
setblock 135 64 62 minecraft:oak_sapling
setblock 0 319 0 minecraft:gold_block strict
setblock 159 -64 159 minecraft:diamond_block strict
fillbiome 128 48 48 159 80 80 minecraft:cherry_grove
fillbiome 0 0 0 31 31 31 minecraft:dark_forest
summon minecraft:armor_stand 141.5 64.0 55.5 {NoGravity:1b,ShowArms:1b,equipment:{head:{id:"minecraft:iron_helmet",count:1}},Pose:{RightArm:[250.0f,10.0f,0.0f]}}
summon minecraft:item_frame 145 66 58 {Facing:2b,Item:{id:"minecraft:compass",count:1},ItemRotation:3b,Fixed:1b}
summon minecraft:block_display 140.0 70.0 55.0 {block_state:{Name:"minecraft:lantern",Properties:{hanging:"true"}},transformation:{left_rotation:[0f,0f,0f,1f],right_rotation:[0f,0f,0f,1f],translation:[0f,0f,0f],scale:[2f,2f,2f]}}
summon minecraft:text_display 143.0 71.0 51.0 {text:{text:"Testhaus",color:"gold"},billboard:"center"}
summon minecraft:villager 144.5 64.0 55.5 {NoAI:1b,CustomName:"Testperson",PersistenceRequired:1b}
