
void FUN_1400826b4(longlong *param_1,undefined8 param_2,undefined8 param_3,int param_4,int param_5,
                  float *param_6,int param_7,undefined4 param_8,float param_9,undefined8 *param_10,
                  char param_11,char param_12,longlong param_13,int param_14)

{
  float *pfVar1;
  float fVar2;
  float fVar3;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  undefined8 uStack_70;
  float local_68;
  float fStack_64;
  float fStack_60;
  float fStack_5c;
  undefined4 local_58;
  undefined4 uStack_54;
  float fStack_50;
  float fStack_4c;
  undefined8 local_48;
  undefined8 uStack_40;
  
  pfVar1 = param_6;
  if ((*param_6 != 0.0) || (param_6[1] != 0.0)) {
    if ((*(float *)(param_1 + 0x11) == (float)*(int *)((longlong)param_1 + 0x2c)) &&
       (((*(float *)((longlong)param_1 + 0x8c) == (float)(int)param_1[6] && (param_11 == '\0')) &&
        (param_12 == '\0')))) {
      local_88 = *param_10;
      local_78 = CONCAT44(param_6[1],*param_6);
      FUN_140080b2c(param_1,param_2,param_3,&local_78,param_7,param_8,param_9,&local_88,param_13);
    }
    else {
      FUN_14006d008(&local_68);
      fStack_50 = *(float *)(param_1 + 0x11);
      fStack_4c = *(float *)((longlong)param_1 + 0x8c);
      local_58 = 0;
      uStack_54 = 0;
      fVar3 = (float)param_5 * fStack_4c + (float)param_14;
      fVar2 = (float)param_4 * fStack_50 + (float)param_14;
      fStack_5c = (fStack_4c + fVar3) - (float)(param_14 * 2);
      fStack_60 = (fStack_50 + fVar2) - (float)(param_14 * 2);
      local_68 = fVar2;
      if (param_11 != '\0') {
        local_68 = fStack_60;
        fStack_60 = fVar2;
      }
      fStack_64 = fVar3;
      if (param_12 != '\0') {
        fStack_64 = fStack_5c;
        fStack_5c = fVar3;
      }
      if (param_7 != 0) {
        param_6._0_4_ = fStack_50;
        param_6._4_4_ = fStack_4c;
        FUN_14008b718(&local_88,&param_6,param_7);
      }
      FUN_14006d014(&local_58);
      local_78 = *(undefined8 *)pfVar1;
      FUN_14006d048(&local_58,param_7,&local_78);
      if ((param_13 == 0) || (param_9 != 0.0)) {
        local_88 = CONCAT44(fStack_64,local_68);
        uStack_80 = CONCAT44(fStack_5c,fStack_60);
        local_48 = CONCAT44(uStack_54,local_58);
        uStack_40 = CONCAT44(fStack_4c,fStack_50);
        local_78 = *param_10;
        (**(code **)(*param_1 + 0x18))(param_1,&local_48,&local_88,param_8,param_9,&local_78);
      }
      else {
        local_78 = CONCAT44(fStack_64,local_68);
        uStack_70 = CONCAT44(fStack_5c,fStack_60);
        local_88 = CONCAT44(uStack_54,local_58);
        uStack_80 = CONCAT44(fStack_4c,fStack_50);
        FUN_14007bf80(param_13,param_1,&local_88,&local_78,param_8);
      }
    }
  }
  return;
}

