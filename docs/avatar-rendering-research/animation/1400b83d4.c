
void FUN_1400b83d4(longlong param_1)

{
  longlong lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float local_res8;
  float local_resc;
  float local_b8;
  float local_b4;
  float local_a8;
  float local_a4;
  undefined1 local_98 [16];
  undefined8 local_88;
  undefined8 local_80;
  
  *(undefined1 *)(param_1 + 0x1294) = 0xf;
  DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  *(undefined1 *)(param_1 + 0x12d1) = 0;
  *(undefined4 *)(param_1 + 0x12b8) = 0;
  *(undefined4 *)(param_1 + 0x12c0) = 0;
  *(undefined4 *)(param_1 + 0x129c) = 0;
  if ((*(short *)(param_1 + 0x12) == 0x6f4) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) {
    DAT_14040a874 = DAT_14040a874 + 9;
    fVar3 = *(float *)(param_1 + 0x1240);
    fVar4 = *(float *)(param_1 + 0x1248);
    fVar2 = *(float *)(param_1 + 0x124c);
    if (DAT_14040a878 < 81.0203) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    lVar1 = *(longlong *)(param_1 + 0x15d0);
    if (lVar1 != 0) {
      local_80 = 0xf;
      local_88 = 0;
      local_98[0] = 0;
      if (*(longlong *)(lVar1 + 0x2a8) == 0) {
        FUN_140004e60(local_98,"audio/mlaunch.wav",0x11);
      }
      else {
        FUN_140004d38(local_98,lVar1 + 0x298,0,0xffffffffffffffff);
      }
      FUN_1402448a4(*(undefined8 *)(param_1 + 0x15d0),local_98);
    }
    fVar5 = (fVar2 - 30.0) + *(float *)(param_1 + 0x1340);
    fVar6 = fVar5 + 10.0;
    fVar2 = (float)(int)((uint)*(byte *)(param_1 + 0x1265) * -2 + 1);
    fVar3 = (fVar4 - fVar3) * 0.5 + fVar3 + (*(float *)(param_1 + 0x133c) + 8.0) * fVar2;
    if (*(char *)(param_1 + 0x1266) == '\0') {
      fVar4 = fVar3 - fVar2 * 18.0;
      local_b8 = fVar4;
      local_b4 = fVar5;
      local_a8 = fVar3;
      local_a4 = fVar6;
      FUN_14008bb6c(&local_a8,&local_b8);
      local_res8 = fVar4 - fVar3;
      local_resc = fVar5 - fVar6;
      FUN_14000ebec(&local_res8);
      lVar1 = FUN_1401b4b9c();
      FUN_14019a410(lVar1 + 200,0x54,fVar4,fVar5,fVar3,fVar6,0,0);
      lVar1 = FUN_1401b4b9c();
      FUN_14019a410(lVar1 + 200,0x55,fVar4,fVar5,0,0x3f800000,0,0);
      fVar4 = fVar4 + (float)(int)((uint)*(byte *)(param_1 + 0x1265) * -2 + 1) * 26.0;
      local_b8 = fVar3;
      local_b4 = fVar6;
      local_a8 = fVar4;
      local_a4 = fVar5;
      FUN_14008bb6c(&local_b8,&local_a8);
      local_res8 = fVar4 - fVar3;
      local_resc = fVar5 - fVar6;
      FUN_14000ebec(&local_res8);
      lVar1 = FUN_1401b4b9c();
      FUN_14019a410(lVar1 + 200,0x54,fVar4,fVar5,fVar3,fVar6,0,0);
      lVar1 = FUN_1401b4b9c();
      FUN_14019a410(lVar1 + 200,0x55,fVar4,fVar5,0,0x3f800000,0,0);
    }
  }
  return;
}


