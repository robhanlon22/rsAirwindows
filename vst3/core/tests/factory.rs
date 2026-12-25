//! Exercise both factory layouts from the SDK side of the ABI.
use std::mem::MaybeUninit;
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use airwindows_vst3_core::{Product, Role, ascii, wide};
use vst3::Steinberg::{
    FUnknown, IPluginFactory2, IPluginFactory2Trait, IPluginFactoryTrait, kInvalidArgument,
    kNoInterface, kResultOk,
};
use vst3::{ComPtr, Interface};

const PRODUCT: Product<'_> = Product {
    key: *b"test-key",
    name: "Test",
    vendor: "Vendor",
    url: "https://example.org",
    version: "247",
    subcategories: "Fx|Analyzer",
};

#[test]
fn fixed_strings_fit_whole_characters_and_terminators() {
    assert_eq!(ascii::<0>("no space"), []);
    assert_eq!(ascii::<3>("abc"), [97, 98, 0]);
    let s = "A\u{1d11e}";
    assert_eq!(wide::<3>(s), [0x41, 0, 0]);
    assert_eq!(wide::<4>(s), [0x41, 0xd834, 0xdd1e, 0]);
}

#[test]
fn both_layouts_report_the_callers_metadata_and_only_create_declared_roles() {
    for split in [false, true] {
        let calls = Arc::new([AtomicUsize::new(0), AtomicUsize::new(0)]);
        let make = |index: usize| {
            let calls = Arc::clone(&calls);
            move || {
                calls[index].fetch_add(1, Ordering::Relaxed);
                None
            }
        };
        let raw = if split {
            PRODUCT.split(make(0), make(1))
        } else {
            PRODUCT.single(make(0))
        };
        // SAFETY: The product hands the host one owned reference.
        let factory = unsafe { ComPtr::from_raw(raw) }.expect("factory");
        let extended = factory.cast::<IPluginFactory2>().expect("factory 2");
        let count = if split { 2 } else { 1 };
        // SAFETY: The factory references live throughout. Slots are either null
        // for rejection or writable for one record, read only on success.
        unsafe {
            assert_eq!(factory.countClasses(), count);
            assert_eq!(factory.getFactoryInfo(ptr::null_mut()), kInvalidArgument);
            let mut vendor = MaybeUninit::uninit();
            assert_eq!(factory.getFactoryInfo(vendor.as_mut_ptr()), kResultOk);
            let vendor = vendor.assume_init();
            assert_eq!(vendor.vendor, ascii(PRODUCT.vendor));
            assert_eq!(vendor.url, ascii(PRODUCT.url));
            let mut details = MaybeUninit::uninit();
            for index in [-1, count] {
                assert_eq!(
                    extended.getClassInfo2(index, details.as_mut_ptr()),
                    kInvalidArgument
                );
            }
            assert_eq!(extended.getClassInfo2(0, ptr::null_mut()), kInvalidArgument);
            for (index, role) in [(0, Role::Processor), (1, Role::Controller)] {
                let cid = role.id(PRODUCT.key);
                if index < count {
                    assert_eq!(
                        extended.getClassInfo2(index, details.as_mut_ptr()),
                        kResultOk
                    );
                    let record = details.assume_init_ref();
                    assert_eq!(record.cid, cid);
                    assert_eq!(record.name, ascii(PRODUCT.name));
                    assert_eq!(record.vendor, ascii(PRODUCT.vendor));
                    assert_eq!(record.version, ascii("247"));
                    assert_eq!(record.sdkVersion, ascii("VST 3.8.0"));
                    assert_eq!(
                        record.subCategories,
                        ascii(if index == 0 { "Fx|Analyzer" } else { "" })
                    );
                }
                let mut output = ptr::dangling_mut();
                let iid = FUnknown::IID.as_ptr().cast();
                assert_eq!(
                    factory.createInstance(cid.as_ptr(), iid, ptr::null_mut()),
                    kInvalidArgument
                );
                assert_eq!(
                    factory.createInstance(cid.as_ptr(), iid, &raw mut output),
                    kNoInterface
                );
                assert!(output.is_null());
            }
        }
        assert_eq!(calls[0].load(Ordering::Relaxed), 1);
        assert_eq!(calls[1].load(Ordering::Relaxed), usize::from(split));
    }
}
