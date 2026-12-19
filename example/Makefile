all: main.bin

%.o: %.s
	arm-none-eabi-as -mcpu=cortex-m3 -mthumb $< -o $@

%.elf: %.o link.ld
	arm-none-eabi-ld -T link.ld $< -o $@

%.bin: %.elf
	arm-none-eabi-objcopy -O binary $< $@

clean:
	rm -f *.o *.elf *.bin
