
void FUN_1400b89b8(longlong param_1)

{
  undefined1 local_28 [16];
  undefined8 local_18;
  undefined8 local_10;
  
  local_18 = 0;
  local_10 = 0xf;
  local_28[0] = 0;
  FUN_140004e60(local_28,"audio/whistle.wav",0x11);
  FUN_1402448a4(*(undefined8 *)(param_1 + 0x15d0),local_28);
  *(undefined2 *)(param_1 + 0x12d1) = 0;
  *(undefined4 *)(param_1 + 0x12b8) = 0;
  *(undefined4 *)(param_1 + 0x129c) = 0;
  *(undefined4 *)(param_1 + 0x12d8) = 0;
  *(undefined1 *)(param_1 + 0x1294) = 0x16;
  *(undefined4 *)(param_1 + 0x12c0) = 0xbf800000;
  return;
}


