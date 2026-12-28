use crate::render::Theme;
use owo_colors::{OwoColorize, Rgb};

/// Returns complete ASCII art lines matching the detected OS or `--logo` override.
pub fn raw_logo_for(os_name: &str) -> &'static [&'static str] {
    let os = os_name.to_lowercase();

    if os.contains("ubuntu") {
        &[
            "            .-/+oossssoo+/-.            ",
            "        `:+ssssssssssssssssss+:`        ",
            "      -+ssssssssssssssssssyyssss+-      ",
            "    .ossssssssssssssssssdMMMNysssso.    ",
            "   /ssssssssssshdmmNNmmyNMMMMhssssss/   ",
            "  +ssssssssshmydMMMMMMMNddddyssssssss+  ",
            " /sssssssshNMMMyhhyyyyhmNMMMNhssssssss/ ",
            ".ssssssssdMMMNhsssssssssshNMMMdssssssss.",
            "+sssshhhyNMMNyssssssssssssyNMMMysssssss+",
            "ossyNMMMNyMMhsssssssssssssshmmmhssssssso",
            "ossyNMMMNyMMhsssssssssssssshmmmhssssssso",
            "+sssshhhyNMMNyssssssssssssyNMMMysssssss+",
            ".ssssssssdMMMNhsssssssssshNMMMdssssssss.",
            " /sssssssshNMMMyhhyyyyhdNMMMNhssssssss/ ",
            "  +sssssssssdmydMMMMMMMMddddyssssssss+  ",
            "   /ssssssssssshdmNNNNmyNMMMMhssssss/   ",
            "    .ossssssssssssssssssdMMMNysssso.    ",
            "      -+sssssssssssssssssyyyssss+-      ",
            "        `:+ssssssssssssssssss+:`        ",
            "            .-/+oossssoo+/-.            ",
        ]
    } else if os.contains("omarchy") {
        &[
            "         ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄         ",
            "       ▄████████████████████▄       ",
            "      ████████▀      ▀████████      ",
            "     ███████▀          ▀███████     ",
            "     ███████    ▄▄▄▄    ███████     ",
            "     ███████   ██████   ███████     ",
            "     ███████    ▀▀▀▀    ███████     ",
            "     ███████▄          ▄███████     ",
            "      ████████▄      ▄████████      ",
            "       ▀████████████████████▀       ",
            "         ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀         ",
            "      █▀█ █▄█ ▄▀█ █▀█ █▀▀ █ █ █▄█   ",
            "      █▄█ █ █ █▀█ █▀▄ █▄▄ █▀█  █    ",
        ]
    } else if os.contains("arch") {
        &[
            "                   -`                   ",
            "                  .o+`                  ",
            "                 `ooo/                  ",
            "                `+oooo:                 ",
            "               `+oooooo:                ",
            "               -+oooooo+:               ",
            "             `/:-:++oooo+:              ",
            "            `/++++/+++++++:             ",
            "           `/++++++++++++++:            ",
            "          `/+++ooooooooooooo/`          ",
            "         ./ooosssso++osssssso+`         ",
            "        .oossssso-````/ossssss+`        ",
            "       -osssssso.      :ssssssso.       ",
            "      :osssssss/        osssso+++.      ",
            "     /ossssssss/        +ssssooo/-      ",
            "   `/ossssso+/:-        -:/+osssso+-    ",
            "  `+sso+:-`                 `.-/+oso:   ",
            " `++:.                           `-/+/  ",
            " .`                                 `/  ",
        ]
    } else if os.contains("fedora") {
        &[
            "             .',;::::;,'.             ",
            "         .';:cccccccccccc:;,.         ",
            "      .;cccccccccccccccccccccc;.      ",
            "    .:cccccccccccccccccccccccccc:.    ",
            "  .;ccccccccccccc;.:dddl:.;ccccccc;.  ",
            " .:ccccccccccccc;OWMKOOXMWd;ccccccc:. ",
            ".:ccccccccccccc;KMMc;cc;xMMc;ccccccc:.",
            ",cccccccccccccc;MMM.;cc;;WW:;cccccccc,",
            ":cccccccccccccc;MMM.;cccccccccccccccc:",
            ":ccccccc;oxOOOo;MMM0OOk.;cccccccccccc:",
            "cccccc;0MMKxdd:;MMMkddc.;cccccccccccc;",
            "ccccc;XM0';cccc;MMM.;cccccccccccccccc'",
            "ccccc;MMo;ccccc;MMW.;ccccccccccccccc; ",
            "ccccc;0MNc.ccc.xMMd;ccccccccccccccc;  ",
            "cccccc;dNMWXXXWM0:;cccccccccccccc:,   ",
            "cccccccc;.:odl:.;cccccccccccccc:,.    ",
            ":cccccccccccccccccccccccccccc:'.      ",
            ".:cccccccccccccccccccccc:;,..         ",
            "  '::cccccccccccccc::;,.              ",
        ]
    } else if os.contains("debian") {
        &[
            "       _,met$$$$$gg.          ",
            "    ,g$$$$$$$$$$$$$$$P.       ",
            "  ,g$$P\"     \"\"\"Y$$.\".        ",
            " ,$$P'              `$$$.     ",
            "',$$P       ,ggs.     `$$b:   ",
            "`d$$'     ,$P\"'   .    $$$    ",
            " $$P      d$'     ,    $$P    ",
            " $$:      $$.   -    ,d$$'    ",
            " $$;      Y$b._   _,d$P'      ",
            " Y$$.    `.`\"Y$$$$P\"'         ",
            " `$$b      \"-.__              ",
            "  `Y$$                        ",
            "   `Y$$.                      ",
            "     `$$b.                    ",
            "       `Y$$b.                 ",
            "          `\"Y$b._             ",
            "              `\"\"\"            ",
        ]
    } else if os.contains("manjaro") {
        &[
            "██████████████████  ████████",
            "██████████████████  ████████",
            "██████████████████  ████████",
            "██████████████████  ████████",
            "████████            ████████",
            "████████  ████████  ████████",
            "████████  ████████  ████████",
            "████████  ████████  ████████",
            "████████  ████████  ████████",
            "████████  ████████  ████████",
            "████████  ████████  ████████",
            "████████  ████████  ████████",
            "████████  ████████  ████████",
            "████████  ████████  ████████",
        ]
    } else if os.contains("mint") {
        &[
            "             ...-:::::-...             ",
            "          .-MMMMMMMMMMMMMMM-.          ",
            "      .-MMMM`..-:::::::-..`MMMM-.      ",
            "    .:MMMM.:MMMMMMMMMMMMMMM:.MMMM:.    ",
            "   -MMM-M---MMMMMMMMMMMMMMMMMMM.MMM-   ",
            " `:MMM:MM`  :MMMM:....::-...-MMMM:MMM:`",
            " :MMM:MMM`  :MM:`  ``    ``  `:MMM:MMM:",
            ".MMM.MMMM`  :MM.  -MM.  .MM-  `MMMM.MMM.",
            ":MMM:MMMM`  :MM.  -MM-  .MM:  `MMMM-MMM:",
            ":MMM:MMMM`  :MM.  -MM-  .MM:  `MMMM:MMM:",
            ":MMM:MMMM`  :MM.  -MM-  .MM:  `MMMM-MMM:",
            ".MMM.MMMM`  :MM:--:MM:--:MM:  `MMMM.MMM.",
            " :MMM:MMM-  `-MMMMMMMMMMMM-`  -MMM-MMM:",
            "  :MMM:MMM:`                `:MMM:MMM: ",
            "   .MMM.MMMM:--------------:MMMM.MMM.  ",
            "     '-MMMM.-MMMMMMMMMMMMMMM-.MMMM-'   ",
            "       '.-MMMM``--:::::--``MMMM-.'     ",
            "            '-MMMMMMMMMMMMM-'          ",
            "               ``-:::::-``             ",
        ]
    } else if os.contains("pop") {
        &[
            "             /////////////             ",
            "         /////////////////////         ",
            "      ///////*767////////////////      ",
            "    //////7676767676*//////////////    ",
            "   /////76767//7676767//////////////   ",
            "  /////767676///*76767///////////////  ",
            " ///////767676///76767.///7676*/////// ",
            "/////////767676//76767///767676////////",
            "//////////76767676767////76767/////////",
            "///////////76767676//////7676//////////",
            "////////////,7676,///////767///////////",
            "/////////////*7676///////76////////////",
            "///////////////7676////////////////////",
            " ///////////////7676///767//////////// ",
            "  //////////////////////'////////////  ",
            "   //////.7676767676767676767,//////   ",
            "    /////767676767676767676767/////    ",
            "      ///////////////////////////      ",
            "         /////////////////////         ",
            "             /////////////             ",
        ]
    } else if os.contains("suse") {
        &[
            "           .;ldkO0000Okdl;.           ",
            "       .;d00xl:^''''''^:ok00d;.       ",
            "     .d00l'                'o00d.     ",
            "   .d0Kd'  Okxol:;,.          :O0d.   ",
            "  .OKKKK0kOKKKKKKKKKKOxo:,      lKO.  ",
            " ,0KKKKKKKKKKKKKKKK0P^,,,^dx:    ;00, ",
            ".OKKKKKKKKKKKKKKKKk'.oOPPb.'0k.   cKO.",
            ":KKKKKKKKKKKKKKKKK: kKx..dd lKd   'OK:",
            "dKKKKKKKKKKKOx0KKKd ^0KKKO' kKKc   dKd",
            "dKKKKKKKKKKKK;.;oOKx,..^..;kKKK0.  dKd",
            ":KKKKKKKKKKKK0o;...^cdxxOK0O/^^'  .0K:",
            " kKKKKKKKKKKKKKKK0x;,,......,;od  lKk ",
            " '0KKKKKKKKKKKKKKKKKKKKK00KKOo^  c00' ",
            "  'kKKKOxddxkOO00000Okxoc;''   .dKk'  ",
            "    l0Ko.                    .c00l'   ",
            "     'l0Kk:.              .;xK0l'     ",
            "        'lkK0xl:;,,,,;:ldO0kl'        ",
            "            '^:ldxkkkkxdl:^'          ",
        ]
    } else if os.contains("cachy") {
        &[
            "           .-------------------------:          ",
            "          .+=========================.          ",
            "         :++===++==================-       :++- ",
            "        :*++====+++++=============-        .==: ",
            "       -*+++=====+***++==========:              ",
            "      =*++++========------------:               ",
            "     =*+++++=====-                     ...      ",
            "   .+*+++++=-===:                    .=+++=:    ",
            "  :++++=====-==:                     -*****+    ",
            " :++========-=.                      .=+**+.    ",
            ".+==========-.                          .       ",
            " :++==========-`                                ",
            "  :++===========`                      .:-      ",
            "   .=++==========-.                 .-+++++=    ",
            "     .=++===========-.           .-+*++++++=    ",
            "       .=++=============-:....:-+*++++++++=     ",
            "         .=++============================-      ",
            "           .=++++++++++++++++++++++++++=:       ",
        ]
    } else if os.contains("endeavour") {
        &[
            "                     ./o.                     ",
            "                   ./sssso-                   ",
            "                 `:osssssss+-                 ",
            "               `:+sssssssssso/.               ",
            "             `-/ossssssssssssso/.             ",
            "           `-/+sssssssssssssssso+:`           ",
            "         `-:/+sssssssssssssssssso+/.          ",
            "       `.://osssssssssssssssssssso++-         ",
            "      .://+ssssssssssssssssssssssso++:        ",
            "    .:///ossssssssssssssssssssssssso++:       ",
            "  `:////ssssssssssssssssssssssssssso+++.      ",
            "`-////+ssssssssssssssssssssssssssso++++-      ",
            " `..-+oosssssssssssssssssssssssso+++++/`      ",
            "   ./++++++++++++++++++++++++++++++/:.        ",
            "  `:::::::::::::::::::::::::------``          ",
        ]
    } else if os.contains("alpine") {
        &[
            "       .hddddddddddddddddddddddh.       ",
            "      :dddddddddddddddddddddddddd:      ",
            "     /dddddddddddddddddddddddddddd/     ",
            "    +dddddddddddddddddddddddddddddd+    ",
            "  `sdddddddddddddddddddddddddddddddds`  ",
            " `ydddddddddddd++hdddddddddddddddddddy` ",
            ".hddddddddddd+`  `+ddddh:-sdddddddddddh.",
            "hdddddddddd+`      `+y:    .sddddddddddh",
            "ddddddddh+`   `//`   `.`     -sddddddddd",
            "ddddddh+`   `/hddh/`   `:s-    -sddddddd",
            "ddddh+`   `/+/dddddh/`   `+s-    -sddddd",
            "ddd+`   `/o` :dddddddh/`   `oy-    .yddd",
            "hdddyo+ohddyosdddddddddho+oydddy++ohdddh",
            ".hddddddddddddddddddddddddddddddddddddh.",
            " `yddddddddddddddddddddddddddddddddddy` ",
            "  `sdddddddddddddddddddddddddddddddds`  ",
            "    +dddddddddddddddddddddddddddddd+    ",
            "     /dddddddddddddddddddddddddddd/     ",
            "      :dddddddddddddddddddddddddd:      ",
            "       .hddddddddddddddddddddddh.       ",
        ]
    } else if os.contains("alma") {
        &[
            "         'c:.                         ",
            "        lkkkx, ..       ..   ,cc,     ",
            "        okkkk:ckkx'  .lxkkx.okkkkd    ",
            "        .:llcokkx'  :kkkxkko:xkkd,    ",
            "      .xkkkkdood:  ;kx,  .lkxlll;     ",
            "       xkkx.       xk'     xkkkkk:    ",
            "       'xkx.       xd      .....,.    ",
            "      .. :xkl'     :c      ..''..     ",
            "    .dkx'  .:ldl:'. '  ':lollldkkko;  ",
            "  .''lkkko'                     ckkkx.",
            "'xkkkd:kkd.       ..  ;'        :kkxo.",
            ",xkkkd;kk'      ,d;    ld.   ':dkd::cc",
            " .,,.;xkko'.';lxo.      dx,  :kkk'xkkk",
            "     'dkkkkkxo:.        ;kx  .kkk:;xkk",
            "       .....   .;dk:.   lkk.  :;,.    ",
            "             :kkkkkkkdoxkkx           ",
            "              ,c,,;;;:xkkd.           ",
            "                ;kkkkl...             ",
            "                ;kkkkl                ",
            "                 ,od;                 ",
        ]
    } else if os.contains("mx") {
        &[
            "MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMNMMMMMMMMM",
            "MMMMMMMMMMNs..yMMMMMMMMMMMMMm: +NMMMMMMM",
            "MMMMMMMMMN+    :mMMMMMMMMMNo` -dMMMMMMMM",
            "MMMMMMMMMMMs.   `oNMMMMMMh- `sNMMMMMMMMM",
            "MMMMMMMMMMMMN/    -hMMMN+  :dMMMMMMMMMMM",
            "MMMMMMMMMMMMMMh-    +ms. .sMMMMMMMMMMMMM",
            "MMMMMMMMMMMMMMMN+`   `  +NMMMMMMMMMMMMMM",
            "MMMMMMMMMMMMMMNMMd:    .dMMMMMMMMMMMMMMM",
            "MMMMMMMMMMMMm/-hMd-     `sNMMMMMMMMMMMMM",
            "MMMMMMMMMMNo`   -` :m/    -hMMMMMMMMMMMM",
            "MMMMMMMMMd:       /NMMh-    +NMMMMMMMMMM",
            "MMMMMMMMy`       :NMMMMN+`   `oMMMMMMMMM",
            "MMMMMMm/        /NMMMMMMMd-    -hMMMMMMM",
            "MMMMMh-        :NMMMMMMMMMNo`    +NMMMMM",
            "MMMMy`        +MMMMMMMMMMMMMm:    `oMMMM",
            "MMm/         :NMMMMMMMMMMMMMMMd-    -hMM",
            "MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM",
        ]
    } else if os.contains("rocky") {
        &[
            "          __wgliliiligw_,          ",
            "       _williiiiiiliilililw,       ",
            "     _%iiiiiilililiiiiiiiiiii_     ",
            "   .Qliiiililiiiiiiililililiilm.   ",
            "  _iiiiiliiiiiililiiiiiiiiiiliil,  ",
            " .lililiiilililiiiilililililiiiii, ",
            "_liiiiiiliiiiiiiliiiiiF{iiiiiilili,",
            "jliililiiilililiiili@`  ~ililiiiiiL",
            "iiiliiiiliiiiiiili>`      ^liililii",
            "liliiiliiilililii`         -9liiiil",
            "iiiiiliiliiiiii~             \"4lili",
            "4ililiiiiilil~|      -w,       )4lf",
            "-liiiiililiF'       _liig,       )'",
            " )iiiliii@`       _QIililig,       ",
            "  )iiii>`       .Qliliiiililw      ",
            "   )<>~       .mliiiiiliiiiiil,    ",
            "            _gllilililiililii~     ",
            "           giliiiiiiiiiiiiT`       ",
            "          -^~$ililili~^'           ",
        ]
    } else if os.contains("zorin") {
        &[
            "        `osssssssssssssssssssso`        ",
            "       .osssssssssssssssssssssso.       ",
            "      .+oooooooooooooooooooooooo+.      ",
            "                                        ",
            "                                        ",
            "  `::::::::::::::::::::::.         .:`  ",
            " `+ssssssssssssssssss+:.`     `.:+ss+`  ",
            ".ossssssssssssssso/.       `-+osssssso. ",
            "ssssssssssssso/-`      `-/ossssssssssss ",
            ".ossssssso/-`      .-/osssssssssssssso. ",
            " `+sss+:.      `.:+ssssssssssssssssss+` ",
            "  `:.         .::::::::::::::::::::::`  ",
            "                                        ",
            "                                        ",
            "      .+oooooooooooooooooooooooo+.      ",
            "       -osssssssssssssssssssssso-       ",
            "        `osssssssssssssssssssso`        ",
        ]
    } else if os.contains("elementary") {
        &[
            "         eeeeeeeeeeeeeeeee         ",
            "      eeeeeeeeeeeeeeeeeeeeeee      ",
            "    eeeee  eeeeeeeeeeee   eeeee    ",
            "  eeee   eeeee       eee     eeee  ",
            " eeee   eeee          eee     eeee ",
            "eee    eee            eee       eee",
            "eee   eee            eee        eee",
            "ee    eee           eeee       eeee",
            "ee    eee         eeeee      eeeeee",
            "ee    eee       eeeee      eeeee ee",
            "eee   eeee   eeeeee      eeeee  eee",
            "eee    eeeeeeeeee     eeeeee    eee",
            " eeeeeeeeeeeeeeeeeeeeeeee    eeeee ",
            "  eeeeeeee eeeeeeeeeeee      eeee  ",
            "    eeeee                 eeeee    ",
            "      eeeeeee         eeeeeee      ",
            "         eeeeeeeeeeeeeeeee         ",
        ]
    } else if os.contains("raspberry") || os.contains("raspbian") {
        &[
            "   `.::///+:/-.        --///+//-:``   ",
            "  `+oooooooooooo:   `+oooooooooooo:   ",
            "   /oooo++//ooooo:  ooooo+//+ooooo.   ",
            "   `+ooooooo:-:oo-  +o+::/ooooooo:    ",
            "    `:oooooooo+``    `.oooooooo+-     ",
            "      `:++ooo/.        :+ooo+/.`      ",
            "         ...`  `.----.` ``..          ",
            "      .::::-``:::::::::.`-:::-`       ",
            "     -:::-`   .:::::::`  `-:::-       ",
            "    `::.  `.--.`  `` `.---.``.::`     ",
            "        .::::::::`  -::::::::` `      ",
            "  .::` .:::::::::- `::::::::::``::.   ",
            " -:::` ::::::::::.  ::::::::::.`:::-  ",
            " ::::  -::::::::.   `-::::::::  ::::  ",
            " -::-   .-:::-.``....``.-::-.   -::-  ",
            "  .. ``       .::::::::.     `..`..   ",
            "    -:::-`   -::::::::::`  .:::::`    ",
            "    :::::::` -::::::::::` :::::::.    ",
            "    .:::::::  -::::::::. ::::::::     ",
            "     `-:::::`   ..--.`   ::::::.`     ",
        ]
    } else if os.contains("bazzite") {
        &[
            "  ████████████████████▄   ",
            "  ██████████████████████▄ ",
            "  █████▛▀▀▀▀▀▀▀▀▀▜███████ ",
            "  █████           ███████ ",
            "  █████           ██████▛ ",
            "  █████████████████████▛  ",
            "  █████████████████████▙  ",
            "  █████           ██████▙ ",
            "  █████           ███████ ",
            "  █████▙▄▄▄▄▄▄▄▄▄▟███████ ",
            "  ██████████████████████▛ ",
            "  ████████████████████▛   ",
        ]
    } else if os.contains("nix") {
        &[
            "          ▗▄▄▄       ▗▄▄▄▄    ▄▄▄▖          ",
            "          ▜███▙       ▜███▙  ▟███▛          ",
            "           ▜███▙       ▜███▙▟███▛           ",
            "            ▜███▙       ▜██████▛            ",
            "     ▟█████████████████▙ ▜████▛     ▟▙      ",
            "    ▟███████████████████▙ ▜███▙    ▟██▙     ",
            "           ▄▄▄▄▖           ▜███▙  ▟███▛     ",
            "          ▟███▛             ▜██▛ ▟███▛      ",
            "         ▟███▛               ▜▛ ▟███▛       ",
            "▟███████████▛                  ▟██████████▙ ",
            "▜██████████▛                  ▟███████████▛ ",
            "      ▟███▛ ▟▙               ▟███▛          ",
            "     ▟███▛ ▟██▙             ▟███▛           ",
            "    ▟███▛  ▜███▙           ▝▀▀▀▀            ",
            "    ▜██▛    ▜███▙ ▜███████████████████▛     ",
            "     ▜▛     ▟████▙ ▜█████████████████▛      ",
            "           ▟██████▙       ▜███▙             ",
            "          ▟███▛▜███▙       ▜███▙            ",
            "         ▟███▛  ▜███▙       ▜███▙           ",
            "         ▝▀▀▀    ▀▀▀▀▘       ▀▀▀▘           ",
        ]
    } else if os.contains("tux") || os.contains("linux") {
        &[
            "        .--.        ",
            "       |o_o |       ",
            "       |:_/ |       ",
            "      //   \\ \\      ",
            "     (|     | )     ",
            "    /'\\_   _/`\\     ",
            "    \\___)=(___/     ",
        ]
    } else if os.contains("macos") || os.contains("darwin") {
        &[
            "                    'c.          ",
            "                 ,xNMM.          ",
            "               .OMMMMo           ",
            "               OMMM0,            ",
            "     .;loddo:' loolloddol;.      ",
            "   cKMMMMMMMMMMNWMMMMMMMMMM0:    ",
            " .KMMMMMMMMMMMMMMMMMMMMMMMWd.    ",
            " XMMMMMMMMMMMMMMMMMMMMMMMX.      ",
            ";MMMMMMMMMMMMMMMMMMMMMMMM:       ",
            ":MMMMMMMMMMMMMMMMMMMMMMMM:       ",
            ".MMMMMMMMMMMMMMMMMMMMMMMMX.      ",
            " kMMMMMMMMMMMMMMMMMMMMMMMMWd.    ",
            " .XMMMMMMMMMMMMMMMMMMMMMMMMMMk   ",
            "  .XMMMMMMMMMMMMMMMMMMMMMMMMK.   ",
            "    kMMMMMMMMMMMMMMMMMMMMMMd     ",
            "     ;KMMMMMMMWXXWMMMMMMMk.      ",
            "       .cooc,.    .,coo:.        ",
        ]
    } else if os.contains("windows") {
        &[
            "################  ################",
            "################  ################",
            "################  ################",
            "################  ################",
            "################  ################",
            "################  ################",
            "################  ################",
            "                                  ",
            "################  ################",
            "################  ################",
            "################  ################",
            "################  ################",
            "################  ################",
            "################  ################",
            "################  ################",
        ]
    } else {
        // Default Pulsefetch emblem
        &[
            "       ██████████████       ",
            "     ██              ██     ",
            "   ██       ████       ██   ",
            "  ██      ██    ██      ██  ",
            " ██     ██        ██     ██ ",
            " ██   ██   ██████   ██   ██ ",
            " ██     ██        ██     ██ ",
            "  ██      ██    ██      ██  ",
            "   ██       ████       ██   ",
            "     ██              ██     ",
            "       ██████████████       ",
        ]
    }
}

/// Applies a smooth 2D diagonal TrueColor gradient across all lines of the ASCII logo.
///
/// Returns `(styled_lines, visual_width)` where `visual_width` is the raw character
/// width of the widest line (excluding invisible ANSI color codes) so the caller can
/// pad empty rows cleanly.
pub fn render_logo(os_name: &str, theme: Theme, no_color: bool) -> (Vec<String>, usize) {
    let raw_lines = raw_logo_for(os_name);

    // Measure the widest line in plain characters before adding ANSI escape sequences.
    let width = raw_lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    let height = raw_lines.len().max(1);

    let mut styled = Vec::with_capacity(raw_lines.len());

    for (row_idx, line) in raw_lines.iter().enumerate() {
        // Pad every line to `width` so all rows align flush on the right.
        let padded = format!("{line:<width$}");

        if no_color {
            styled.push(padded);
            continue;
        }

        let mut colored_line = String::new();
        for (col_idx, ch) in padded.chars().enumerate() {
            if ch == ' ' {
                // Keep spaces uncolored to avoid unnecessary ANSI sequences.
                colored_line.push(' ');
                continue;
            }

            // Compute a diagonal blend factor `t` in [0.0, 1.0] combining row and column.
            let tx = if width > 1 {
                col_idx as f32 / (width - 1) as f32
            } else {
                0.0
            };
            let ty = if height > 1 {
                row_idx as f32 / (height - 1) as f32
            } else {
                0.0
            };
            let t = (tx * 0.65 + ty * 0.35).clamp(0.0, 1.0);

            // Linearly interpolate RGB channels from `grad_start` to `grad_end`.
            let r = (theme.grad_start.0 as f32
                + (theme.grad_end.0 as f32 - theme.grad_start.0 as f32) * t)
                .round() as u8;
            let g = (theme.grad_start.1 as f32
                + (theme.grad_end.1 as f32 - theme.grad_start.1 as f32) * t)
                .round() as u8;
            let b = (theme.grad_start.2 as f32
                + (theme.grad_end.2 as f32 - theme.grad_start.2 as f32) * t)
                .round() as u8;

            colored_line.push_str(&format!("{}", ch.color(Rgb(r, g, b)).bold()));
        }

        styled.push(colored_line);
    }

    (styled, width)
}

/// Loads a custom ASCII logo from `path` (expanding a leading `~/`), pads all lines
/// to a uniform width, and applies the active theme's vertical gradient.
pub fn render_logo_file(path: &str, theme: &Theme, no_color: bool) -> Option<(Vec<String>, usize)> {
    let expanded = if let Some(rest) = path.strip_prefix("~/") {
        std::env::var("HOME")
            .map(|home| std::path::PathBuf::from(home).join(rest))
            .unwrap_or_else(|_| std::path::PathBuf::from(path))
    } else {
        std::path::PathBuf::from(path)
    };

    let content = std::fs::read_to_string(&expanded).ok()?;
    let raw_lines: Vec<&str> = content.lines().collect();
    if raw_lines.is_empty() {
        return None;
    }

    let width = raw_lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0);
    let total = raw_lines.len().max(1);

    let rendered = raw_lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let pad = " ".repeat(width.saturating_sub(line.chars().count()));
            let padded = format!("{line}{pad}");
            if no_color {
                padded
            } else {
                let t = if total > 1 {
                    i as f32 / (total - 1) as f32
                } else {
                    0.0
                };
                let r = (theme.grad_start.0 as f32
                    + (theme.grad_end.0 as f32 - theme.grad_start.0 as f32) * t)
                    .round() as u8;
                let g = (theme.grad_start.1 as f32
                    + (theme.grad_end.1 as f32 - theme.grad_start.1 as f32) * t)
                    .round() as u8;
                let b = (theme.grad_start.2 as f32
                    + (theme.grad_end.2 as f32 - theme.grad_start.2 as f32) * t)
                    .round() as u8;
                format!("{}", padded.color(Rgb(r, g, b)))
            }
        })
        .collect();

    Some((rendered, width))
}
