#include <stdio.h>
#include <inttypes.h>
#include <string.h>

#include "fluteffi.h"

static int32_t g_handle = 0;

int32_t open_file(const struct CUDPEndpoint *endpoint,
                  const struct CObjectMetadata *meta,
                  uint64_t tsi,
                  uint64_t toi)
{
    char *file = c_object_metadata_content_location(meta);
    int32_t handle = g_handle++;
    printf("%u Open file %s\n", handle, file);
    c_str_destroy(file);
    return handle;
}

int32_t write_file(int32_t handle, const unsigned char *data, size_t len)
{
    printf("%u Write %u\n", handle, len);
    return 0;
}

void complete_file(int32_t handle)
{
    printf("%u File completed\n", handle);
}

void error_file(int32_t handle)
{
    printf("%u File error\n", handle);
}

void set_cache_duration(const struct CUDPEndpoint *endpoint,
                        uint64_t tsi,
                        uint64_t toi,
                        const struct CObjectMetadata *meta)
{
}

void fdt_received(const struct CUDPEndpoint *endpoint,
                  uint64_t tsi,
                  const char *fdt_xml,
                  uint64_t expires_time,
                  uint64_t now)
{
    printf("FDT is received !\n");
    printf("%s\n", fdt_xml);
}

void on_file_transferred(const struct CEvent *evt, uint64_t now)
{
    if (evt->evt_type == 0)
    {
        printf("Transfer Start for object toi=%" PRIu64 "\n", evt->toi);
    }
    else if (evt->evt_type == 1)
    {
        printf("Transfer Done for object toi=%" PRIu64 "\n", evt->toi);
    }
}

void on_file_interrupted(int32_t handle)
{
    printf("%u File transfer interrupted\n", handle);
}

bool check_md5_enabled_cb(int32_t handle)
{
    return true;
}

CSender *create_sender(const struct CUDPEndpoint *endpoint, uint64_t tsi)
{
    CSenderConfig *sender_config = c_sender_config_new();
    COti *oti = c_oti_new_no_code(1400, 255);
    CSender *sender = c_sender_new(endpoint, 1, oti, sender_config);
    c_sender_subscribe(sender, on_file_transferred);
    c_sender_config_destroy(&sender_config);
    c_oti_destroy(&oti);
    return sender;
}

CObjectWriterAction on_file_received_action(const struct CUDPEndpoint *endpoint, uint64_t tsi, uint64_t toi, const struct CObjectMetadata *meta)
{
    return StoreObject;
}

CMultiReceiver *create_multi_receiver()
{
    CReceiverConfig *receiver_config = c_receiver_config_new();
    CObjectWriterBuilder *builder = c_object_writer_builder_new(open_file, write_file, complete_file,
                                                                error_file, on_file_interrupted, set_cache_duration, 
                                                                fdt_received, check_md5_enabled_cb, on_file_received_action);
    CMultiReceiver *receiver = c_multi_receiver_new(builder, receiver_config, false);
    c_receiver_config_destroy(&receiver_config);
    c_object_writer_builder_destroy(&builder);
    return receiver;
}

void main()
{
    c_logger_init();

    CUDPEndpoint *endpoint = c_udp_endpoint_new("227.0.0.1", "224.0.23.14", 3937);
    CMultiReceiver *receiver = create_multi_receiver();
    CSender *sender = create_sender(endpoint, 1);

    // Create an Object and put it in the carousel
    const char *data = "hello_world";
    const char *content_location = "http://example.com/hello.txt";

    CCarouselRepeat carousel_repeat_mode = {.mode = DelayBetweenTransfers, .param = 1000};
    CTargetAcquisition target_acquisition = {.mode = TargetAcquisitionAsFastAsPossible, .param = 0};
    CCacheControl cache_control = {.mode = CacheControlExpires, .param = 10000};

    uint8_t cenc = 0; // No CENC

    CObjectDesc *obj = c_object_desc_new_from_buffer(data, strlen(data), content_location, "text", 1,
                                                     carousel_repeat_mode,
                                                     target_acquisition,
                                                     cache_control, cenc, true, NULL, true);
    uint64_t _toi = c_sender_add_object(sender, 0, &obj);
    // Publish the FDT
    c_sender_publish(sender, c_now());

    while (true)
    {
        // Encode data to ALC/LCT
        size_t len = 0;
        char *data = c_sender_read(sender, &len, c_now());
        if (data == NULL)
        {
            // No more data to encode
            break;
        }

        // Decode ALC/LCT to reconstruct the file
        bool success = c_multi_receiver_push(receiver, endpoint, data, len, c_now());
        if (success == false)
        {
            printf("Fail to push packet to FLUTE receiver\n");
        }

        c_sender_read_free_data(data, len);
    }

    c_multi_receiver_cleanup(receiver, c_now());
    c_udp_endpoint_destroy(&endpoint);
    c_multi_receiver_destroy(&receiver);
    c_sender_destroy(&sender);
}
