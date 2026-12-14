
longlong FUN_140252b00(void)

{
  longlong lVar1;
  longlong lVar2;
  undefined1 local_28 [16];
  undefined8 local_18;
  undefined8 local_10;
  
  lVar2 = FUN_1400a6e18();
  lVar1 = lVar2 + 0x1270;
  if ((*(int *)(lVar2 + 0x1290) == 2000000000) && (*(longlong *)(lVar2 + 0x12d0) == 0)) {
    local_18 = 0;
    local_28[0] = 0;
    local_10 = 0xf;
    FUN_140004e60(local_28,"game/tile_grid_overlay.rttex",0x1c);
    FUN_140080178(lVar1,local_28,1);
    FUN_1400824f4(lVar1,0x20,0x20);
    FUN_140080d10(lVar1,0);
  }
  return lVar1;
}


