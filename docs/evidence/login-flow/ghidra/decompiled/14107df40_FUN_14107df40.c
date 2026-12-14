// function: FUN_14107df40 @ 14107df40
// callers:
// STRING 140978910 = H..)............H.../8..........H...............@SH.. H......H..uaH......H.\$0H......
// STRING 14107dfbf = H.....
// STRING 14107dfc8 = .C.....v.
// STRING 14107e02b = H...m....H...H..H.D$ H.D$0.(
// STRING 1411a6480 = H.L$.H.T$.L.D$.L.L$ SW.h(

void FUN_14107df40(longlong param_1,undefined8 param_2,undefined4 param_3,undefined8 param_4,
                  undefined8 param_5)

{
  longlong lVar1;
  undefined8 uVar2;
  undefined8 uVar3;
  undefined *puVar4;
  longlong *plVar5;
  undefined4 uVar6;
  undefined8 *puStack_68;
  undefined8 *puStack_60;
  undefined8 **ppuStack_58;
  undefined1 auStack_48 [32];
  
  FUN_1411a6480(&UNK_141d684c0);
  *(undefined4 *)(param_1 + 0x45c) = 3;
  lVar1 = FUN_140978910();
  *(undefined4 *)(*(longlong *)(lVar1 + 0xad0) + 0xf0) = 0;
  lVar1 = FUN_140978910();
  *(undefined4 *)(lVar1 + 0xd70) = *(undefined4 *)(param_1 + 0x414);
  lVar1 = FUN_140978910();
  plVar5 = (longlong *)(param_1 + 0x3f0);
  if (*(char *)(lVar1 + 0xd74) == '\0') {
    lVar1 = FUN_140978910();
    if (*(char *)(lVar1 + 0xd76) == '\0') {
      lVar1 = FUN_140978910();
      uVar6 = *(undefined4 *)(param_1 + 0x410);
      if (*(char *)(lVar1 + 0xd77) == '\0') {
        if (0xf < *(ulonglong *)(param_1 + 0x408)) {
          plVar5 = (longlong *)*plVar5;
        }
        puVar4 = &UNK_141d68568;
      }
      else {
        if (0xf < *(ulonglong *)(param_1 + 0x408)) {
          plVar5 = (longlong *)*plVar5;
        }
        puVar4 = &UNK_141d68538;
      }
    }
    else {
      uVar6 = *(undefined4 *)(param_1 + 0x410);
      if (0xf < *(ulonglong *)(param_1 + 0x408)) {
        plVar5 = (longlong *)*plVar5;
      }
      puVar4 = &UNK_141d68508;
    }
  }
  else {
    uVar6 = *(undefined4 *)(param_1 + 0x410);
    if (0xf < *(ulonglong *)(param_1 + 0x408)) {
      plVar5 = (longlong *)*plVar5;
    }
    puVar4 = &UNK_141d684d8;
  }
  FUN_140d3cba0(puVar4,plVar5,uVar6);
  uVar2 = FUN_140a08e80();
  ppuStack_58 = &puStack_68;
  puStack_68 = (undefined8 *)FUN_14175de24(0x28);
  if (puStack_68 == (undefined8 *)0x0) {
    puStack_68 = (undefined8 *)0x0;
  }
  else {
    *puStack_68 = &UNK_141d67e38;
    puStack_60 = puStack_68;
    FUN_140614a80(puStack_68 + 1,param_5);
  }
  puStack_60 = (undefined8 *)0x0;
  uVar3 = FUN_140614a80(auStack_48,param_2);
  FUN_140a08ea0(uVar2,uVar3,param_3,&puStack_68);
  return;
}


