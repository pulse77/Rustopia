
void FUN_140080b2c(longlong *param_1,undefined8 param_2,undefined8 param_3,undefined8 *param_4,
                  undefined4 param_5,undefined4 param_6,undefined4 param_7,undefined8 *param_8,
                  longlong param_9)

{
  undefined8 uVar1;
  undefined8 uVar2;
  float local_res8;
  float local_resc;
  undefined1 local_res20 [8];
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  undefined8 uStack_60;
  undefined8 local_58;
  undefined8 uStack_50;
  undefined8 local_48;
  undefined8 uStack_40;
  
  local_78 = 0;
  uVar1 = local_78;
  local_res8 = (float)*(int *)((longlong)param_1 + 0x2c);
  local_resc = (float)(int)param_1[6];
  uStack_70 = CONCAT44(local_resc,local_res8);
  uVar2 = uStack_70;
  local_68 = 0;
  uStack_60 = uStack_70;
  FUN_14008b718(local_res20,&local_res8,param_5);
  FUN_14006d014(&local_68);
  local_78 = *param_4;
  FUN_14006d048(&local_68,param_5,&local_78);
  if (param_9 == 0) {
    local_48 = local_68;
    uStack_40 = uStack_60;
    local_78 = *param_8;
    local_58 = 0;
    uStack_50 = uVar2;
    (**(code **)(*param_1 + 0x18))(param_1,&local_48,&local_58,param_6,param_7,&local_78);
  }
  else {
    local_58 = local_68;
    uStack_50 = uStack_60;
    local_78 = uVar1;
    uStack_70 = uVar2;
    FUN_14007bf80(param_9,param_1,&local_58,&local_78,param_6);
  }
  return;
}

