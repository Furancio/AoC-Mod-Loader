from pathlib import Path
import base64, ctypes, hashlib, json, os, shlex, struct, subprocess, sys, tempfile, zlib, shutil
def require(cond,text):
    if not cond: raise ValueError(text)
def once(s,a,b):
    require(s.count(a)==1,'Unsupported Recomp source: '+a[:32])
    return s.replace(a,b)
def transform(name,s):
    if name=='menu_win.cpp':
        s='extern "C" void loader_toggle(void);\n'+s
        return once(s,'// bit 30: auto-repeat','''if (w == VK_F2) {
            if (!(l & (1 << 30))) loader_toggle();
            *res = 0;
            return 1;
        }
        // bit 30: auto-repeat''')
    if name=='mods.c':
        return once(s,'    if (m->romfs[0] && has_file(m->romfs))', '''    char shop_name[256] = {0}, overlay[2048] = {0};
    if (plat_getenv("AOC_SHOP_NAME",shop_name,sizeof shop_name) && !strcmp(shop_name,m->name) &&
        plat_getenv("AOC_SHOP_ROOT",overlay,sizeof overlay) && plat_dir_exists(overlay))
        snprintf(m->romfs,sizeof m->romfs,"%s",overlay);
    if (m->romfs[0] && has_file(m->romfs))''')
    if name=='cheats.c':
        return once(s,'void cheats_frame(uint64_t frame) {',SHOP_C+'\nvoid cheats_frame(uint64_t frame) {\n    if(frame>=60 && frame%6==0) loader_shop();')
    s=once(s,'static std::atomic<int> g_open;', 'static std::atomic<int> loader_open;\nstatic std::atomic<int> g_open;')
    s=once(s,'if (!open) g_quick.store(0);','if (!open) { g_quick.store(0); loader_open.store(0); }')
    s=once(s,'if (!g_failed_flag()) change_open(-1);','''if (g_failed_flag()) return;
    if (loader_open.exchange(0)) { g_reset.store(1); return; }
    change_open(-1);
}
extern "C" void loader_toggle(void) {
    if (g_failed_flag()) return;
    if (loader_open.load()) { change_open(0); return; }
    loader_open.store(1);
    g_quick.store(0);
    g_reset.store(1);
    change_open(1);''')
    s=once(s,'TAB_ADVANCED, TAB_MODS, TAB_CHEATS','TAB_ADVANCED, TAB_CHEATS')
    s=once(s,'UI_MENU_TAB_MODS,     UI_MENU_TAB_CHEATS','UI_MENU_TAB_CHEATS')
    s=once(s,'case TAB_MODS: tab_mods(scale); break;','')
    a=s.index('// ---- Mods:');b=s.index('// ---- the window:',a)
    s=s[:a]+LOADER_PANEL+s[b:]
    s=once(s,'static int fonts_up(float scale) {',LOADER_ATLAS_DECL+'static int fonts_up(float scale) {')
    s=once(s,'''    vk_queue_lock();   // the upload submits on the queue and waits for it
    int ok = ImGui_ImplVulkan_CreateFontsTexture();''',LOADER_ATLAS_ADD+'''    vk_queue_lock();   // the upload submits on the queue and waits for it
    int ok = ImGui_ImplVulkan_CreateFontsTexture();''')
    s=once(s,'    for (uint8_t *d : data) free(d);\n','    for (uint8_t *d : data) free(d);\n    free(loader_serif_data);\n    loader_serif_data = NULL;\n')
    return once(s,'if (g_quick.load()) layout_quick','if (loader_open.load()) loader_panel(t->width,t->height,scale);\n        else if (g_quick.load()) layout_quick')

# The loader's icon (icon/make_icon.py): 128x128 alpha mask, zlib + base64. Drawn in gold in the F2 panel.
LOADER_ICON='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'
LOADER_ATLAS_DECL='''// AoC Mod Loader: its icon and a serif face, added to the menu's font atlas
static ImFont *loader_serif;
static uint8_t *loader_serif_data;
static ImVec2 loader_uv0, loader_uv1;
static int loader_has_icon;
static const unsigned char loader_icon_a[128 * 128] = {'''+','.join(map(str,zlib.decompress(base64.b64decode(LOADER_ICON))))+'''};
'''
LOADER_ATLAS_ADD=r"""    {   // AoC Mod Loader: Georgia Bold for its titles (left out if missing) and its icon in a custom rect of the atlas
        loader_serif = nullptr;
        free(loader_serif_data);
        loader_serif_data = NULL;
        char gp[512];
        const char *windir = getenv("WINDIR");
        snprintf(gp, sizeof gp, "%s\\Fonts\\georgiab.ttf", windir ? windir : "C:\\Windows");
        uint64_t gsz = 0;
        loader_serif_data = plat_file_read(gp, &gsz);
        if (loader_serif_data && gsz > 100 && font_usable(loader_serif_data, gsz)) {
            ImFontConfig gc;
            gc.FontDataOwnedByAtlas = false;
            loader_serif = fa->AddFontFromMemoryTTF(loader_serif_data, (int)gsz, 52.0f * scale, &gc, fa->GetGlyphRangesDefault());
        }
        int icon = fa->AddCustomRectRegular(128, 128);
        unsigned char *px = nullptr;
        int tw = 0, th = 0;
        fa->GetTexDataAsRGBA32(&px, &tw, &th);
        loader_has_icon = 0;
        if (px && icon >= 0) {
            const ImFontAtlasCustomRect *rc = fa->GetCustomRectByIndex(icon);
            if (rc->IsPacked()) {
                for (int y = 0; y < 128; y++)
                    for (int x = 0; x < 128; x++) {
                        unsigned char *q = px + 4 * ((rc->Y + y) * tw + rc->X + x);
                        q[0] = q[1] = q[2] = 255;
                        q[3] = loader_icon_a[y * 128 + x];
                    }
                fa->CalcCustomRectUV(rc, &loader_uv0, &loader_uv1);
                loader_has_icon = 1;
            }
        }
    }
"""
LOADER_PANEL=r"""// AoC Mod Loader: the F2 panel, drawn like the launcher (night-blue cards, gold accents, the loader's icon).
static ImU32 lcol(int r,int g,int b,float a=1.0f){return IM_COL32(r,g,b,(int)(a*255.0f+0.5f));}
static ImU32 lmix(ImU32 x,ImU32 y,float t){
    ImVec4 a=ImGui::ColorConvertU32ToFloat4(x),b=ImGui::ColorConvertU32ToFloat4(y);
    return ImGui::ColorConvertFloat4ToU32(ImVec4(a.x+(b.x-a.x)*t,a.y+(b.y-a.y)*t,a.z+(b.z-a.z)*t,a.w+(b.w-a.w)*t));
}
static ImVec2 ltext(ImDrawList *dl,ImFont *f,float size,ImVec2 p,ImU32 col,const char *t,float ax=0,float ay=0){
    ImVec2 sz=f->CalcTextSizeA(size,FLT_MAX,0,t);
    dl->AddText(f,size,ImVec2(floorf(p.x-sz.x*ax),floorf(p.y-sz.y*ay)),col,t);
    return sz;
}
static void loader_panel(uint32_t w,uint32_t h,float scale) {
    const ImU32 INK=lcol(0x0B,0x13,0x24),CARD=lcol(0x10,0x1C,0x36),FIELD=lcol(0x0A,0x12,0x22),LINE=lcol(0x26,0x38,0x5E),
        MUTED=lcol(0x8F,0x9B,0xB5),GOLD=lcol(0xE8,0xB9,0x4A),GOLDL=lcol(0xF4,0xCE,0x78),GDIM=lcol(0x8A,0x6E,0x32),
        GREEN=lcol(0x5C,0xD6,0x9B),WHITE=lcol(255,255,255),TOP=lcol(0x1A,0x34,0x60);
    const float k=1.3f*scale;   // launcher pixels -> menu pixels (the menu is sized for 1080 lines)
    #define P(v) ((v)*k)
    int count=0;
    for(int i=0;i<mods_count();++i) {
        const ModInfo *m=mods_at(i);
        if(m && m->enabled && m->problem==MOD_OK) count++;
    }
    ImGui::SetNextWindowPos(ImVec2(w*.5f,h*.5f),ImGuiCond_Always,ImVec2(.5f,.5f));
    ImGui::SetNextWindowSize(ImVec2(fminf(w*.90f,P(820)),fminf(h*.84f,P(520))),ImGuiCond_Always);
    ImGui::PushStyleVar(ImGuiStyleVar_WindowPadding,ImVec2(0,0));
    ImGui::PushStyleVar(ImGuiStyleVar_WindowRounding,P(16));
    ImGui::PushStyleVar(ImGuiStyleVar_WindowBorderSize,fmaxf(1.0f,P(1)));
    ImGui::PushStyleVar(ImGuiStyleVar_ItemSpacing,ImVec2(0,P(7)));
    ImGui::PushStyleVar(ImGuiStyleVar_ScrollbarSize,P(8));
    ImGui::PushStyleVar(ImGuiStyleVar_ScrollbarRounding,P(4));
    ImGui::PushStyleColor(ImGuiCol_WindowBg,ImGui::ColorConvertU32ToFloat4(lcol(0x0B,0x13,0x24,0.97f)));
    ImGui::PushStyleColor(ImGuiCol_Border,ImGui::ColorConvertU32ToFloat4(GDIM));
    ImGui::PushStyleColor(ImGuiCol_ScrollbarBg,ImVec4(0,0,0,0));
    ImGui::PushStyleColor(ImGuiCol_ScrollbarGrab,ImGui::ColorConvertU32ToFloat4(LINE));
    ImGui::PushStyleColor(ImGuiCol_ScrollbarGrabHovered,ImGui::ColorConvertU32ToFloat4(GDIM));
    ImGui::PushStyleColor(ImGuiCol_ScrollbarGrabActive,ImGui::ColorConvertU32ToFloat4(GOLD));
    ImGui::PushStyleColor(ImGuiCol_NavCursor,ImVec4(0,0,0,0));   // the rows and the button draw their own focus
    ImGui::Begin("##loader",nullptr,ImGuiWindowFlags_NoDecoration|ImGuiWindowFlags_NoMove|ImGuiWindowFlags_NoSavedSettings|
                 ImGuiWindowFlags_NoScrollWithMouse);
    ImDrawList *dl=ImGui::GetWindowDrawList();
    ImFont *font=ImGui::GetFont(),*serif=loader_serif?loader_serif:font;
    const ImVec2 o=ImGui::GetWindowPos();
    const float W=ImGui::GetWindowWidth(),H=ImGui::GetWindowHeight(),m=P(14),t=(float)ImGui::GetTime();

    // ---- left: the launcher's hero panel, with the icon
    ImVec2 a(o.x+m,o.y+m),b(o.x+fmaxf(W*0.34f,P(230)),o.y+H-m);
    float r=P(12),hw=b.x-a.x;
    dl->AddRectFilled(a,ImVec2(b.x,a.y+2*r),TOP,r,ImDrawFlags_RoundCornersTop);
    dl->AddRectFilled(ImVec2(a.x,b.y-2*r),b,FIELD,r,ImDrawFlags_RoundCornersBottom);
    dl->AddRectFilledMultiColor(ImVec2(a.x,a.y+r),ImVec2(b.x,b.y-r),TOP,TOP,FIELD,FIELD);
    dl->AddRect(a,b,lcol(0x8A,0x6E,0x32,0.7f),r,0,fmaxf(1.0f,P(1)));
    ImVec2 c((a.x+b.x)*0.5f,a.y+(b.y-a.y)*0.38f);
    const float rings[4]={0.46f,0.36f,0.26f,0.17f};
    for(int i=0;i<4;i++) {
        float wave=sinf(t*0.7f-i*0.55f)*0.5f+0.5f,rr=hw*rings[i]+wave*P(4);
        ImVec2 pts[4]={ImVec2(c.x,c.y-rr),ImVec2(c.x+rr,c.y),ImVec2(c.x,c.y+rr),ImVec2(c.x-rr,c.y)};
        dl->AddPolyline(pts,4,lcol(0xE8,0xB9,0x4A,(20+i*9+wave*20)/255.0f),ImDrawFlags_Closed,fmaxf(1.0f,P(1)));
    }
    float is=hw*0.40f;
    dl->AddCircleFilled(c,is*0.62f,lcol(0xE8,0xB9,0x4A,0.07f),48);
    if(loader_has_icon)
        dl->AddImage(ImGui::GetIO().Fonts->TexID,ImVec2(c.x-is*0.5f,c.y-is*0.5f),ImVec2(c.x+is*0.5f,c.y+is*0.5f),loader_uv0,loader_uv1,GOLDL);
    float y=c.y+hw*0.32f;
    y+=ltext(dl,serif,P(40),ImVec2(c.x,y),GOLD,"AOC",0.5f).y;
    y+=P(4)+ltext(dl,font,P(12.5f),ImVec2(c.x,y),WHITE,"M O D    L O A D E R",0.5f).y;
    char summary[64]; snprintf(summary,sizeof summary,count?"%d active mod%s":"No active mods",count,count==1?"":"s");
    ltext(dl,font,P(12.5f),ImVec2(c.x,y+P(10)),MUTED,summary,0.5f);
    ImVec2 bc(c.x,b.y-P(30)),bs(P(112),P(26));
    dl->AddRect(ImVec2(bc.x-bs.x*0.5f,bc.y-bs.y*0.5f),ImVec2(bc.x+bs.x*0.5f,bc.y+bs.y*0.5f),GOLD,bs.y*0.5f,0,fmaxf(1.0f,P(1)));
    ltext(dl,font,P(11.5f),bc,GOLD,"VERSION  1.0.2",0.5f,0.5f);

    // ---- right: title, the card with the load order, the footer
    float x0=b.x+P(22),x1=o.x+W-P(22),top=o.y+P(22);
    ImVec2 ts=ltext(dl,serif,P(24),ImVec2(x0,top),WHITE,"Load order");
    ltext(dl,font,P(11.5f),ImVec2(x1,top+ts.y*0.55f),MUTED,"HIGHEST PRIORITY FIRST",1.0f,0.5f);
    float bh=P(38),bw=P(124),fy=o.y+H-P(22)-bh;
    ImVec2 ca(x0,top+ts.y+P(12)),cb(x1,fy-P(14));
    dl->AddRectFilled(ca,cb,CARD,P(14));
    dl->AddRect(ca,cb,LINE,P(14),0,fmaxf(1.0f,P(1)));
    float cy=ca.y+P(14);
    ImVec2 cs=ltext(dl,font,P(12),ImVec2(ca.x+P(16),cy),GOLD,"ACTIVE MODS");
    if(count) { char n[16]; snprintf(n,sizeof n,"%d",count); ltext(dl,font,P(12),ImVec2(cb.x-P(16),cy),MUTED,n,1.0f); }
    ImGui::SetCursorScreenPos(ImVec2(ca.x+P(12),cy+cs.y+P(10)));
    if(ImGui::BeginChild("##active",ImVec2(cb.x-ca.x-P(24),cb.y-(cy+cs.y+P(10))-P(12)),0,ImGuiWindowFlags_NoBackground)) {
        ImDrawList *ld=ImGui::GetWindowDrawList();
        if(!count) {
            ImVec2 mid(ImGui::GetWindowPos().x+ImGui::GetWindowWidth()*0.5f,ImGui::GetWindowPos().y+ImGui::GetWindowHeight()*0.42f);
            ltext(ld,font,P(17),mid,WHITE,"No mods yet",0.5f,1.0f);
            ltext(ld,font,P(12.5f),ImVec2(mid.x,mid.y+P(8)),MUTED,"Turn mods on in the launcher before starting the game.",0.5f,0.0f);
        }
        int n=0;
        for(int i=0;i<mods_count();++i) {
            const ModInfo *mi=mods_at(i);
            if(!mi || !mi->enabled || mi->problem!=MOD_OK) continue;
            ImGui::PushID(i);
            ImVec2 p0=ImGui::GetCursorScreenPos();
            float rw=ImGui::GetContentRegionAvail().x-P(4),rh=P(56);
            ImGui::InvisibleButton("##row",ImVec2(rw,rh));
            float hot=(ImGui::IsItemHovered()||ImGui::IsItemFocused())?1.0f:0.0f;
            ImVec2 p1(p0.x+rw,p0.y+rh);
            ld->AddRectFilled(p0,p1,lmix(FIELD,lcol(24,42,72),hot),P(10));
            ld->AddRect(p0,p1,lmix(LINE,GDIM,hot),P(10),0,fmaxf(1.0f,P(1)));
            if(hot>0) ld->AddRectFilled(ImVec2(p0.x+P(2.5f),p0.y+P(9)),ImVec2(p0.x+P(5.5f),p1.y-P(9)),GOLD,P(2));
            float mid=(p0.y+p1.y)*0.5f;
            ImVec2 ta(p0.x+P(14),mid-P(11)),tb(p0.x+P(54),mid+P(11));   // the launcher's "on" switch
            ld->AddRectFilled(ta,tb,GOLD,P(11));
            ld->AddCircleFilled(ImVec2(tb.x-P(11),mid),P(8),WHITE,24);
            float tx=tb.x+P(14);
            char kinds[96]; kinds[0]=0;
            if(mi->kind&MOD_ROMFS) strcat(kinds,"Game files");
            if(mi->kind&MOD_CHEATS) strcat(kinds,kinds[0]?"  \xc2\xb7  Runtime rules":"Runtime rules");
            if(mi->kind&MOD_EXEFS) strcat(kinds,kinds[0]?"  \xc2\xb7  Code patches":"Code patches");
            char num[16]; snprintf(num,sizeof num,"#%02d",++n);
            ImVec2 ns=font->CalcTextSizeA(P(12),FLT_MAX,0,num);
            ImVec2 qa(p1.x-P(14)-ns.x-P(18),mid-P(13)),qb(p1.x-P(14),mid+P(13));
            ld->AddRectFilled(qa,qb,CARD,P(7));
            ld->AddRect(qa,qb,lmix(LINE,GDIM,hot),P(7),0,fmaxf(1.0f,P(1)));
            ltext(ld,font,P(12),ImVec2((qa.x+qb.x)*0.5f,mid),GOLD,num,0.5f,0.5f);
            ld->PushClipRect(ImVec2(tx,p0.y),ImVec2(qa.x-P(10),p1.y),true);
            ltext(ld,font,P(15.5f),ImVec2(tx+hot*P(2),mid-P(2)),WHITE,mi->name,0,1.0f);
            ltext(ld,font,P(12),ImVec2(tx+hot*P(2),mid+P(3)),GREEN,kinds[0]?kinds:"Mod",0,0);
            ld->PopClipRect();
            ImGui::PopID();
        }
    }
    ImGui::EndChild();

    // footer: key hints on the left, the launcher's gold pill button on the right
    ImGui::SetCursorScreenPos(ImVec2(x1-bw,fy));
    bool close=ImGui::InvisibleButton("##close",ImVec2(bw,bh));
    ImGui::SetItemDefaultFocus();
    float hot=(ImGui::IsItemHovered()||ImGui::IsItemFocused())?1.0f:0.0f,down=ImGui::IsItemActive()?1.0f:0.0f;
    ImVec2 qa(x1-bw,fy),qb(x1,fy+bh);
    float grow=hot*P(1.5f)-down*P(1.5f);
    qa=ImVec2(qa.x+P(2)-grow,qa.y+P(2)-grow);qb=ImVec2(qb.x-P(2)+grow,qb.y-P(2)+grow);
    if(hot>0) dl->AddRectFilled(ImVec2(qa.x-P(3),qa.y-P(3)),ImVec2(qb.x+P(3),qb.y+P(3)),lcol(0xE8,0xB9,0x4A,0.18f),(qb.y-qa.y)*0.5f+P(3));
    dl->AddRectFilled(qa,qb,lmix(GOLD,GOLDL,hot),(qb.y-qa.y)*0.5f);
    ltext(dl,font,P(15),ImVec2((qa.x+qb.x)*0.5f,(qa.y+qb.y)*0.5f),INK,"CLOSE",0.5f,0.5f);
    float hy=fy+bh*0.5f,hx=x0+P(2);
    const char *keys[3][2]={{"F2","Close"},{"F1","Settings"},{nullptr,"Mods are set up in the launcher"}};
    for(auto &kv:keys) {
        float need=font->CalcTextSizeA(P(12),FLT_MAX,0,kv[1]).x+(kv[0]?P(40):0);
        if(hx+need>x1-bw-P(16)) break;
        if(kv[0]) {
            ImVec2 ks=font->CalcTextSizeA(P(11.5f),FLT_MAX,0,kv[0]);
            ImVec2 ka(hx,hy-P(11)),kb(hx+ks.x+P(14),hy+P(11));
            dl->AddRectFilled(ka,kb,FIELD,P(7));
            dl->AddRect(ka,kb,LINE,P(7),0,fmaxf(1.0f,P(1)));
            ltext(dl,font,P(11.5f),ImVec2((ka.x+kb.x)*0.5f,hy),WHITE,kv[0],0.5f,0.5f);
            hx=kb.x+P(7);
        }
        hx+=ltext(dl,font,P(12),ImVec2(hx,hy),MUTED,kv[1],0,0.5f).x+P(18);
    }
    if(close || ImGui::IsKeyPressed(ImGuiKey_Escape,false) || ImGui::IsKeyPressed(ImGuiKey_GamepadFaceRight,false)) set_open(0);
    ImGui::End();
    ImGui::PopStyleColor(7);
    ImGui::PopStyleVar(6);
    #undef P
}
"""

def trace_shop(text):
    # Native shop confirmation, Recomp 0.6.0. Read-only diagnostics.
    for anchor,event,a,b in [
        ('    if ((uint32_t)x11 == 0) { goto L_7000c61eb0; }','select','x11','0'),
        ('L_7000c61f28:;','bag-full','c->x[14]','c->x[12]'),
        ('L_7000c61f80:;','accepted','c->x[14]','c->x[12]'),
        ('L_7000c61cdc:;','confirm','0','0'),
        ('L_7000c6158c:;','quantity','x8','0'),
        ('L_7000c61a94:;','checkout','0','0')]:
        line=f'    loader_shop_event(c->x[19],"{event}",(unsigned)({a}),(unsigned)({b}));'
        text=once(text,anchor,(anchor+'\n'+line if anchor.startswith('L') else line+'\n'+anchor))
    return 'extern void loader_shop_event(unsigned long long,const char *,unsigned,unsigned);\n'+text

def patch(game,dest):
    root=game.parents[1]
    require((root/'VERSION').read_text().strip()=='0.6.0','Mod Loader requires Recomp 0.6.0')
    win=root/'build/win' 
    ninja=(win/'host.ninja').read_text(encoding='utf8')
    args=next(x for x in ninja.splitlines() if x.startswith('build ') and ': link ' in x).split(': link ')[1]
    objs=[Path(x.replace('$:',':')).resolve() for x in args.split()]
    require(all(x.is_relative_to(win) and x.suffix in ('.a','.o') and x.is_file() for x in objs),'Incomplete local Recomp build')
    srcs=['ui/menu.cpp','ui/menu_win.cpp','mods.c','cheats.c']
    pieces={Path(rel).name: transform(Path(rel).name,(root/'runtime'/rel).read_text(encoding='utf8')) for rel in srcs}
    pieces['main_0146.c']=trace_shop((win/'generated/main/main_0146.c').read_text(encoding='utf8'))
    # Only the three map builders, never reward handling or facility dispatch.
    for num in (161,164,174):
        name=f'main_{num:04}.c'
        text=(win/'generated/main'/name).read_text(encoding='utf8')
        # Classify first. Never edit the facility check, quest type or ticket.
        write='    { uint64_t ea = c->x[9] + 0x2c7cull; ST32(ea, (uint32_t)c->x[23]); }'
        text=once(text,write,write+"""
    if ((uint32_t)c->x[23]==382 && LD32(c->x[9]+0x2c78)==5 &&
        LD32(c->x[9]+0x2c84)==22 && loader_white()) {
        ST32(c->x[9]+0x2c84,28);
    }""")
        pieces[name]='extern int loader_white(void);\n'+text
    sign=hashlib.sha256((ninja+str(pieces)+str([(x.stat().st_size,x.stat().st_mtime_ns) for x in objs])).encode()).hexdigest()
    marker=dest.with_suffix('.build')
    if dest.exists() and marker.exists() and marker.read_text()==sign+str(dest.stat().st_mtime_ns):return
    mem=ctypes.create_string_buffer(64);mem[0]=64
    require(ctypes.windll.kernel32.GlobalMemoryStatusEx(mem) and int.from_bytes(mem[16:24],'little')>=5*1024**3,'Close other apps to free 5 GiB RAM for the first build.')
    bin=Path('C:/msys64/ucrt64/bin')
    os.environ['PATH']=str(bin)+';'+os.environ['PATH']
    cc=str(bin/'clang.exe')
    flags=['-O2','-fno-strict-aliasing','-march=x86-64-v3','-D_WIN32_WINNT=0x0A00','-Wno-nullability-completeness']
    for inc in [root/'runtime',root/'runtime/ui',win/'generated',win/'host',bin.parent/'include/vma',root/'runtime/third_party/imgui']:
        flags.extend(['-I',str(inc)])
    def run(args):
        p=subprocess.run([cc,*args],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,creationflags=0x08000000)
        if p.returncode:raise ValueError(p.stdout.decode(errors='replace')[-1300:])
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        tmp=Path(tmp)
        shutil.copytree(root/"runtime/ui/fonts",tmp/"fonts")
        for rel in srcs:
            source=tmp/Path(rel).name
            source.write_text(pieces[source.name],encoding='utf8')
            obj=source.with_suffix('.o')
            run([*flags,'-c',str(source),'-o',str(obj)])
            objs[objs.index((win/'host/obj'/rel).with_suffix('.o'))]=obj
        generated=[]
        for name,text in pieces.items():
            if not name.startswith('main_'):continue
            source=tmp/name
            source.write_text(text,encoding='utf8')
            obj=source.with_suffix('.o')
            run([*flags,'-O1','-Wno-return-type','-Wno-unused-label','-fvisibility=hidden','-c',str(source),'-o',str(obj)])
            generated.append(str(obj))
        lib=win/'lib/libacr_guest.a'
        archive=tmp/lib.name
        shutil.copyfile(lib,archive)
        subprocess.run([str(bin/'llvm-ar.exe'),'r',str(archive),*generated],check=True,creationflags=0x08000000)
        objs[objs.index(lib)]=archive
        rsp=tmp/'link.rsp' 
        rsp.write_text('\n'.join('"'+x.as_posix()+'"' for x in objs),encoding='utf8')
        libs='-lpsapi -lbcrypt -luser32 -lgdi32 -ldwmapi -limm32 -lwinmm -lole32 -lshell32 -luuid -lSDL3 -lopus -l:libvpx.a -l:libstdc++.a -l:libwinpthread.a'.split()
        libs.insert(2,str(win/'host/libvulkan-1-delay.a'))
        libs.append('-Wl,-Xlink=-delayload:vulkan-1.dll')
        run(['-fuse-ld=lld','-Wl,--threads=1,--stack,16777216','@'+str(rsp),*libs,'-o',str(tmp/'loader.exe')])
        os.replace(tmp/'loader.exe',dest)
        marker.write_text(sign+str(dest.stat().st_mtime_ns))


def base_files(game,active):
    idx=(game/'romfs-index.bin').read_bytes()
    magic,n,s=struct.unpack_from('<8sQQ',idx)
    require(magic==b'ACRFS1\0\0','Unsupported game index')
    files={}
    for i in range(n):
        a,b,c,d=struct.unpack_from('<QQII',idx,24+24*i)
        name=idx[s+c:s+c+d-1].decode()
        files[name]=(a,b)
    def read(name):
        sources=[p/'romfs'/name for p in active if (p/'romfs'/name).is_file()]
        require(len(sources)<=1,'Conflicting archives: '+name)
        if sources:return sources[0].read_bytes()
        a,b=files[name]
        with open(game/'romfs/romfs.bin','rb') as f:
            f.seek(a)
            return f.read(b)
    return read
def u(b,p=0):return struct.unpack_from('<I',b,p)[0]
def msg(b,j):
    p=16+4*j;p+=u(b,p)
    return b[p:b.index(b'\0',p)].decode()
def texts(b,row,values):
    n=u(b)*2
    strings=[msg(b,j) for j in range(n)]
    require(not any(strings[row*2:row*2+2]),'Material ID already used')
    strings[row*2:row*2+2]=values
    result=bytearray(b[:16+n*4])
    for j,s in enumerate(strings):
        pos=16+j*4
        struct.pack_into('<I',result,pos,len(result)-pos)
        result.extend(s.encode()+b'\0')
    struct.pack_into('<I',result,4,len(result)-16-n*4)
    return result
def block(raw):
    parts=[zlib.compress(raw[i:i+65536],6) for i in range(0,len(raw),65536)]
    def pad(b):return b+bytes(-len(b)%128)
    head=struct.pack('<3I',65536,len(parts),len(raw))+b''.join(struct.pack('<I',4+len(p)) for p in parts)
    return pad(head)+b''.join(pad(struct.pack('<I',len(p))+p) for p in parts)
def compose(game,active,shop,out):
    read=base_files(game,active)
    base=json.loads((shop/'shop/base.json').read_bytes())
    require(base['schema']==1,'Unsupported shop version')
    idx=bytearray(read('data/LinkInfo2.bin'))
    data=bytearray(read('data/LinkData2.bin'))
    changes={}
    def table(i):
        if i in changes:return changes[i]
        a,n,b,flag=struct.unpack_from('<4Q',idx,40+40*i)
        raw=data[a:a+b]
        if not flag:return raw
        count=u(raw,4)
        pos=(12+4*count+127)&~127
        buf=bytearray()
        for j in range(count):
            size=u(raw,12+4*j)
            try:buf+=zlib.decompress(raw[pos+4:pos+4+u(raw,pos)])
            except zlib.error:buf+=raw[pos:pos+size]
            pos=(pos+size+127)&~127
        require(len(buf)==n,'Bad table size')
        return buf
    for key,h in base['tables'].items():
        k=int(key)
        require(hashlib.sha256(table(k)).hexdigest()==h,f'Incompatible game table {k}')
        changes[k]=bytearray((shop/f'shop/tables/{k}').read_bytes())
    offers=[]
    for p in active:
        path=p/'shop/offer.json'
        if not path.is_file():continue
        item=json.loads(path.read_bytes())
        t,e,price,seal,bonus=[item[k] for k in ('ticket','equipment','price','seal','bonus')]
        require(item['schema']==1 and all(type(x)==int for x in (t,e,price,seal,bonus)) and t==177+len(offers) and len(offers)<13 and 296<=e<u(table(7526)) and 0<price<=999999 and 0<=seal<=255 and 0<=bonus<=255,'Invalid or conflicting shop offer')
        stock_limit=item.get('stock',1)
        require(type(stock_limit)==int and 1<=stock_limit<=99,'Stock must be between 1 and 99')
        struct.pack_into('<H',changes[7243],16+7*48+2+2*len(offers),stock_limit)
        w=table(7526)
        icon=struct.unpack_from('<H',w,16+e*56+30)[0]
        require(icon and icon<u(table(7548)) and (p/'romfs/data/LinkData2.bin').is_file(),'Missing equipment')
        m=changes[3939]=table(3939)
        a=16+28*t
        require(not any(m[a:a+28]),'Material already in use')
        m[a:a+28]=m[16+107*28:16+108*28]
        struct.pack_into('<IIHH',m,a+4,0,price,1,1)
        m[a+22]=t
        tiles=changes[3953]=table(3953)
        tiles[16+t*8:24+t*8]=table(7548)[16+icon*8:24+icon*8]
        for j in range(12):
            changes[3954+j]=texts(table(3954+j),t,[item['names'][j],msg(table(7549+j),2*e+1)])
        changes[7243][16+7*48+33+len(offers)]=t
        offers.append(f'{t},{e},{price},{seal},{bonus}')
    data+=bytes(-len(data)%128)
    for k,b in changes.items():
        raw=block(b)
        struct.pack_into('<4Q',idx,40+40*k,len(data),len(b),len(raw),1)
        data+=raw
    for sub in ['asset','data']:(out/sub).mkdir(parents=True,exist_ok=True)
    (out/'data/LinkData2.bin').write_bytes(data)
    (out/'data/LinkInfo2.bin').write_bytes(idx)
    raw=read('asset/ScreenLayout.rdb')
    data=bytearray(read('asset/ScreenLayout.rdb.bin1'))
    idx=bytearray(raw[:32]);pos=32
    art={int(k):v for k,v in base['art'].items()}
    while raw[pos:pos+8]==b'IDRK0000':
        size,span=struct.unpack_from('<QQ',raw,pos+8)
        k=u(raw,pos+36)
        require(48<=size<=len(raw)-pos and span<size,'Invalid RDB')
        end=(pos+size+3)&~3
        if k not in art:idx.extend(raw[pos:end])
        else:
            packed=(shop/f'shop/art/{k}').read_bytes()
            data.extend(bytes(-len(data)%16))
            ref=f'{len(data):x}@{len(packed):x}#1'.encode()+b'\0'
            header=bytearray(raw[pos:pos+size-span])
            struct.pack_into('<QQQ',header,8,len(header)+len(ref),len(ref),art.pop(k))
            idx+=header+ref
            idx+=bytes(-len(idx)%4)
            data+=packed
        pos=end
    require(not art,'Shop artwork missing')
    (out/'asset/ScreenLayout.rdb').write_bytes(idx+raw[pos:])
    (out/'asset/ScreenLayout.rdb.bin1').write_bytes(data)
    return ';'.join(offers)
SHOP_C=r"""
#include <stdio.h>
static uint64_t shop_read(uint64_t a,int n) {
    uint64_t x=0;
    return rd(a,n,&x)?x:0;
}
static uint64_t shop_ptr(uint64_t a){return shop_read(a,8);}
static uint64_t shop_rows(uint64_t list,int t,int count) {
    uint64_t d=shop_ptr(shop_ptr(list+8*t)+8);
    return d && shop_ptr(d+16)==count ? shop_ptr(d+8):0;
}
static unsigned char *shop_row(uint64_t rows,int i,int size) {
    if(!rows)return NULL;
    uint64_t a=shop_ptr(rows+8*i);
    if(!a || in_main(a,size) || !guest_ok(a,size,3))return NULL;
    return (unsigned char *)(uintptr_t)a;
}
static unsigned shop_word(unsigned char *p){return p[0]+256u*p[1];}
int loader_white(void){
    char root[2048];
    if(!plat_getenv("AOC_SHOP_ROOT",root,sizeof root))return 0;
    uint64_t def=shop_ptr(shop_ptr(g_main+0x277ca38)+16);
    uint64_t shop=shop_ptr(shop_ptr(def+56*8)+48)+7*48;
    return shop_read(shop+28,1)==14 && shop_read(shop+29,2)==0x707;
}
void loader_shop_event(unsigned long long ui,const char *event,unsigned a,unsigned b){
    if(!ui || shop_read(ui+0x88,4)!=7 || !loader_white())return;
    rt_log("mod-shop: %s a=%u b=%u qty=%u total=%u can-pay=%u",event,a,b,
        (unsigned)shop_read(ui+0x9c,4),(unsigned)shop_read(ui+0xa0,4),
        (unsigned)shop_read(ui+0xa4,1));
}
static void loader_shop(void){
    static int loaded,n,active;
    static unsigned items[13][5];
    if(!loaded){
        loaded=1;
        char buf[512]={0};
        if(!plat_getenv("AOC_SHOP_ROOT",buf,sizeof buf))return;
        active=1;
        if(!plat_getenv("AOC_SHOP_ITEMS",buf,sizeof buf))return;
        char *p=buf;
        while(*p && n<13){
            unsigned *it=items[n];int used=0;
            if(sscanf(p,"%u,%u,%u,%u,%u%n",it,it+1,it+2,it+3,it+4,&used)!=5 ||
               it[0]!=177+n || it[1]<296 || it[1]>65535 || !it[2] || it[3]>255 || it[4]>255){n=0;return;}
            n++;p+=used;
            if(*p==';')p++;
        }
    }
    if(!active || g_main!=0x7000000000ull)return;
    uint64_t def=shop_ptr(shop_ptr(g_main+0x277ca38)+16);
    uint64_t sv=shop_ptr(shop_ptr(g_main+0x277ca50)+16);
    if(!def||!sv)return;
    uint64_t shop=shop_ptr(shop_ptr(def+56*8)+48)+7*48;
    uint64_t mat=shop_ptr(shop_ptr(def+84*8)+48);
    if(shop_read(shop+28,1)!=14 || shop_read(shop+29,2)!=0x707 || !mat)return;
    unsigned char *quest=shop_row(shop_rows(sv,38,1),0,0x6e9+383);
    unsigned char *stock=shop_row(shop_rows(sv,49,21),14,62);
    unsigned char *bag=shop_row(shop_rows(sv,43,1),0,0x2c2+380);
    uint64_t slots=shop_rows(sv,39,2139);
    if(!quest || quest[0x6e9+382]!=3 || !stock || !bag || !slots || stock[60]>13 || stock[61])return;
    if(stock[60]>n){
        // A provider was removed. Clear only its managed offer, never the material in the bag.
        for(int j=n;j<stock[60];j++)if(stock[40+j]!=177+j || shop_word(stock+2*j)>99)return;
        for(int j=n;j<stock[60];j++)stock[40+j]=stock[2*j]=0;
        stock[60]=n;
    }
    if(!n)return;
    for(int j=0;j<n;j++){
        unsigned t=items[j][0];
        if(shop_read(shop+33+j,1)!=t || shop_read(mat+28*t+8,4)!=items[j][2] ||
           shop_read(mat+28*t+22,1)!=t || (stock[40+j] && stock[40+j]!=t) ||
           shop_word(bag+0x2c2+2*t)>1)return;
    }
    for(int j=n;j<20;j++)if(stock[j+40]||shop_word(stock+j*2))return;
    unsigned char *free_slot=NULL;
    // A session supply per offer, independent of Link's current equipment.
    static unsigned remaining[13],initialized;
    unsigned max_order=0,owned=0,has_weapon=0;
    static const unsigned char empty[144]={0};
    for(int i=0;i<71;i++){
        unsigned char *w=shop_row(slots,i,144);
        if(!w)return;
        unsigned type=shop_word(w+16),order=shop_word(w);
        if(type)has_weapon=1;
        if(order>max_order)max_order=order;
        for(int j=0;j<n;j++)if(type==items[j][1])owned|=1u<<j;
        if(i<10 && !free_slot && !memcmp(w,empty,sizeof empty))free_slot=w;
    }
    // Slot zero can be vacant after a sale. Never grant into a blank profile.
    // Suppress stale saved quantities when the next order cannot be assigned.
    if(!has_weapon || max_order>=65535)free_slot=NULL;
    for(int j=0;j<n;j++){
        unsigned *it=items[j];
        unsigned char *ticket=bag+0x2c2+it[0]*2;
        stock[40+j]=(unsigned char)it[0];
        unsigned limit=(unsigned)shop_read(shop+2+j*2,2);
        if(!limit || limit>99)return;
        if(!(initialized & (1u<<j))){
            remaining[j]=limit;
            initialized|=1u<<j;
        }
        // Single-copy offers keep the original ownership check.
        int available=free_slot && (limit>1 || !(owned&(1u<<j)));
        static unsigned last_state[13];
        unsigned state=1+available+2*shop_word(ticket)+4*has_weapon+8*(max_order>=65535);
        if(last_state[j]!=state){
            rt_log("mod-shop: item=%u available=%d ticket=%u initialized=%u order-full=%d supply=%u",
                it[0],available,shop_word(ticket),has_weapon,max_order>=65535,remaining[j]);
            last_state[j]=state;
        }
        if(available && shop_word(ticket)==1 && !memcmp(free_slot,empty,144)){
            // Native shop handles the price. Redeem one paid material, never write money.
            unsigned char record[144]={0};
            record[0]=(max_order+1)&255;record[1]=(max_order+1)>>8;
            record[16]=it[1]&255;record[17]=it[1]>>8;
            record[86]=it[4];record[131]=it[3];
            memcpy(free_slot,record,144);
            if(!memcmp(free_slot,record,144)){
                ticket[0]=0;
                if(remaining[j])remaining[j]--;
                rt_log("mod-shop: delivered equipment=%u to Link, supply=%u",it[1],remaining[j]);
            }
            free_slot=NULL;available=0;
        }
        // Native shop charges the buyer. Keep its one-ticket bag limit and
        // mirror the remaining supply only when a delivery slot is safe.
        stock[2*j]=(available && !shop_word(ticket)) ? remaining[j] : 0;
        stock[2*j+1]=0;
    }
    stock[60]=(unsigned char)n;
}
"""
def prepare(game,library,names,dest):
    active=[library/name for name in names]
    shops=[p for p in active if (p/'shop/base.json').exists()]
    require(len(shops)<=1,'Enable only one Modded Shop')
    shop=shops[0] if shops else None
    offers=''
    if shop:
        require(not any(p.name.lower().startswith('modded shop -') for p in active),'Disable previous shop versions first')
        offers=compose(game,active,shop,library.parent/'shop-overlay')
    patch(game,dest)
    return dict(name=shop.name if shop else '',items=offers)
if __name__=='__main__':
    game,library=map(Path,sys.argv[1:3])
    print(json.dumps(prepare(game,library,sys.argv[3:],game/'AgeOfCalamityRecomp-loader.exe')))
